//! SRC-M14 — named catalogs for volumes that are not plugged in.
//!
//! Unplugging a drive does not remove its rows from the index — nothing
//! in the daemon has ever pruned them. What was missing is the *identity*
//! that makes those rows useful: once the device is gone, a hit's path is
//! all that survives, and a path cannot answer "which drive was that file
//! on?". A catalog is the small piece of state that can: the volume id
//! the rows are stamped with, the label the device had when it was last
//! seen, and when that was.
//!
//! v1 is deliberately just the registry plus the badge and `volume:`
//! filter it feeds. The catalog *manager* — user notes, per-catalog
//! stats, export/import, merge and forget — is SRC-N69.

use std::collections::BTreeMap;

use freally_rpc::{CatalogInfo, VolumeInfo, VolumeStatus};
use serde::{Deserialize, Serialize};

/// One device Freally has indexed, online or not.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Catalog {
    /// Volume id — the same value stamped onto every row from this
    /// device, and what `volume:` matches against.
    pub id: String,
    /// Display name. Seeded from the volume label the first time the
    /// device is seen; SRC-N69 lets the user change it.
    pub name: String,
    /// Where it was mounted when last seen. Kept for display only — a
    /// removable device can come back on a different mount point.
    pub mount_point: String,
    pub fs_kind: String,
    pub first_seen_ms: u64,
    pub last_seen_ms: u64,
    /// Whether the device was mounted at the last reconcile.
    pub online: bool,
    /// Build 13 (TASK-069): the name was given by a person, so the device's label no longer
    /// replaces it when the device is seen again.
    #[serde(default)]
    pub named_by_person: bool,
}

/// Every catalog the daemon knows about, keyed by volume id.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CatalogRegistry {
    #[serde(default)]
    pub catalogs: BTreeMap<String, Catalog>,
}

impl freally_query::VolumeCatalogs for CatalogRegistry {
    fn resolve(&self, needle: &str) -> Vec<String> {
        self.resolve_filter(needle)
    }
}

/// The key a catalog is filed under, and the value rows are stamped
/// with: the device's own identity when the platform can supply one,
/// otherwise the mount id.
///
/// The fallback is the pre-M14 behaviour and carries its weakness — a
/// reused drive letter looks like the same device — but it only applies
/// where the OS genuinely cannot identify the hardware, rather than
/// everywhere.
pub fn device_key(v: &VolumeInfo) -> &str {
    if v.device_id.is_empty() {
        &v.id
    } else {
        &v.device_id
    }
}

impl CatalogRegistry {
    /// Fold the currently-mounted volumes in: anything detected is
    /// online and has its label and mount point refreshed, anything
    /// previously known but absent is marked offline and kept.
    ///
    /// Returns the ids that went offline during *this* call, plus
    /// whether the registry changed at all (a first sighting, a rename,
    /// a new mount point) so the caller knows to persist.
    pub fn reconcile(&mut self, detected: &[VolumeInfo], now_ms: u64) -> (Vec<String>, bool) {
        let mut went_offline = Vec::new();
        let before = self.catalogs.len();
        let fingerprint = |c: &BTreeMap<String, Catalog>| {
            c.values()
                .map(|x| {
                    (
                        x.id.clone(),
                        x.name.clone(),
                        x.mount_point.clone(),
                        x.online,
                    )
                })
                .collect::<Vec<_>>()
        };
        let prev = fingerprint(&self.catalogs);
        let mut present: std::collections::BTreeSet<&str> = std::collections::BTreeSet::new();

        for v in detected {
            // A volume the OS reports as offline is mounted-but-unreadable
            // (an empty card reader, a disconnected network share). It is
            // not evidence the device is present.
            if v.status == VolumeStatus::Offline {
                continue;
            }
            let key = device_key(v);
            present.insert(key);
            self.catalogs
                .entry(key.to_string())
                .and_modify(|c| {
                    if !c.named_by_person {
                        c.name = pick_name(&c.name, &v.label, key);
                    }
                    c.mount_point = v.mount_point.clone();
                    c.fs_kind = v.fs_kind.clone();
                    c.last_seen_ms = now_ms;
                    c.online = true;
                })
                .or_insert_with(|| Catalog {
                    id: key.to_string(),
                    name: pick_name("", &v.label, key),
                    mount_point: v.mount_point.clone(),
                    fs_kind: v.fs_kind.clone(),
                    first_seen_ms: now_ms,
                    last_seen_ms: now_ms,
                    online: true,
                    named_by_person: false,
                });
        }

        for c in self.catalogs.values_mut() {
            if c.online && !present.contains(c.id.as_str()) {
                c.online = false;
                went_offline.push(c.id.clone());
            }
        }
        let changed = before != self.catalogs.len() || prev != fingerprint(&self.catalogs);
        (went_offline, changed)
    }

    /// Badge data for a row stamped with `volume_id`: the catalog's
    /// display name and whether the device is currently attached.
    /// `None` for rows indexed before SRC-M14, whose volume is empty.
    pub fn badge(&self, volume_id: &str) -> Option<(&str, bool)> {
        if volume_id.is_empty() {
            return None;
        }
        self.catalogs
            .get(volume_id)
            .map(|c| (c.name.as_str(), !c.online))
    }

    /// Resolve a user-typed `volume:` value to the volume ids it means.
    /// Matches a catalog's display name or its id, case-insensitively
    /// and by substring, so `volume:orange` finds "Orange WD 4TB".
    pub fn resolve_filter(&self, needle: &str) -> Vec<String> {
        let needle = needle.trim().to_lowercase();
        if needle.is_empty() {
            return Vec::new();
        }
        self.catalogs
            .values()
            .filter(|c| {
                c.name.to_lowercase().contains(&needle) || c.id.to_lowercase().contains(&needle)
            })
            .map(|c| c.id.clone())
            .collect()
    }

    /// Build 13 (TASK-069): the catalogue `id` called `name` from now on, the device's own label
    /// no longer replacing it. A name is one line of at most 120 characters, and not empty.
    pub fn rename(&mut self, id: &str, name: &str) -> Result<(), String> {
        let name = name.trim();
        if name.is_empty() {
            return Err("a catalogue needs a name".into());
        }
        if name.chars().count() > MAX_NAME || name.chars().any(char::is_control) {
            return Err(format!(
                "a catalogue's name is one line of at most {MAX_NAME} characters"
            ));
        }
        let c = self
            .catalogs
            .get_mut(id)
            .ok_or_else(|| format!("no catalogue `{id}`"))?;
        c.name = name.to_string();
        c.named_by_person = true;
        Ok(())
    }

    /// Build 13 (TASK-069): the catalogue `id` taken off the list, and returned so its rows can be
    /// forgotten. Only a device that is not plugged in: a plugged-in one would be seen again at
    /// the next look, and its rows are the files in front of the person.
    pub fn forget(&mut self, id: &str) -> Result<Catalog, String> {
        match self.catalogs.get(id) {
            None => Err(format!("no catalogue `{id}`")),
            Some(c) if c.online => Err(format!(
                "`{}` is plugged in: only a drive that is not can be forgotten",
                c.name
            )),
            Some(_) => Ok(self.catalogs.remove(id).expect("just found")),
        }
    }

    pub fn to_dto(&self) -> Vec<CatalogInfo> {
        self.catalogs
            .values()
            .map(|c| CatalogInfo {
                id: c.id.clone(),
                name: c.name.clone(),
                mount_point: c.mount_point.clone(),
                fs_kind: c.fs_kind.clone(),
                first_seen_ms: c.first_seen_ms,
                last_seen_ms: c.last_seen_ms,
                online: c.online,
            })
            .collect()
    }
}

/// The longest name a person may give a catalogue.
const MAX_NAME: usize = 120;

/// Prefer a real label over a synthesized one. Detection falls back to
/// the mount point when a device reports no label, and an unlabelled USB
/// stick that later reports a name should adopt it — but a name the user
/// is already seeing should not be replaced by a worse one.
fn pick_name(current: &str, label: &str, id: &str) -> String {
    let label = label.trim();
    if !label.is_empty() {
        return label.to_string();
    }
    if !current.is_empty() {
        return current.to_string();
    }
    id.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Mirrors real detection: `id` is the *mount* (a drive letter,
    /// reusable), `device_id` is the device serial (stable). Passing
    /// them separately is what makes the letter-reuse cases below real
    /// instead of hypothetical.
    fn vol_on(id: &str, device_id: &str, label: &str, status: VolumeStatus) -> VolumeInfo {
        VolumeInfo {
            id: id.to_string(),
            device_id: device_id.to_string(),
            label: label.to_string(),
            mount_point: format!("/mnt/{id}"),
            fs_kind: "exfat".into(),
            used_bytes: 0,
            total_bytes: 1,
            status,
            indexed: true,
            journal_enabled: false,
            journal_buffer_kb: 0,
            allocation_delta_kb: None,
            include_only: None,
            load_recent_changes: false,
            monitor_changes: true,
        }
    }

    /// Convenience for cases where the mount is not the point.
    fn vol(id: &str, label: &str, status: VolumeStatus) -> VolumeInfo {
        vol_on(id, &format!("dev-{id}"), label, status)
    }

    #[test]
    fn a_new_device_is_registered_with_its_label() {
        let mut r = CatalogRegistry::default();
        r.reconcile(&[vol("win-D", "Orange WD 4TB", VolumeStatus::Indexed)], 100);
        let c = &r.catalogs["dev-win-D"];
        assert_eq!(c.name, "Orange WD 4TB");
        assert!(c.online);
        assert_eq!(c.first_seen_ms, 100);
    }

    /// Build 13 (TASK-069): a name a person gives a catalogue stays, whatever label the device
    /// reports the next time it is seen; a name that is empty, too long or more than one line is
    /// refused.
    #[test]
    fn a_name_a_person_gives_stays_when_the_device_is_seen_again() {
        let mut r = CatalogRegistry::default();
        r.reconcile(&[vol("win-D", "Orange WD 4TB", VolumeStatus::Indexed)], 100);
        r.rename("dev-win-D", "  Photo backup  ").unwrap();
        r.reconcile(&[vol("win-D", "NEW LABEL", VolumeStatus::Indexed)], 200);
        assert_eq!(r.catalogs["dev-win-D"].name, "Photo backup");
        assert!(r.rename("dev-win-D", "   ").is_err());
        assert!(r.rename("dev-win-D", "two\nlines").is_err());
        assert!(r.rename("dev-win-D", &"x".repeat(121)).is_err());
        assert!(r.rename("nobody", "x").is_err());
        assert_eq!(
            r.catalogs["dev-win-D"].name, "Photo backup",
            "a refused name changes nothing"
        );
    }

    /// Build 13 (TASK-069): only a drive that is not plugged in can be forgotten.
    #[test]
    fn only_a_drive_not_plugged_in_is_forgotten() {
        let mut r = CatalogRegistry::default();
        r.reconcile(
            &[
                vol("win-D", "Orange WD 4TB", VolumeStatus::Indexed),
                vol("win-E", "Old stick", VolumeStatus::Indexed),
            ],
            100,
        );
        r.reconcile(&[vol("win-D", "Orange WD 4TB", VolumeStatus::Indexed)], 200);
        let err = r.forget("dev-win-D").unwrap_err();
        assert!(err.contains("plugged in"), "{err}");
        assert!(r.catalogs.contains_key("dev-win-D"));
        let gone = r.forget("dev-win-E").unwrap();
        assert_eq!(gone.name, "Old stick");
        assert!(!r.catalogs.contains_key("dev-win-E"));
        assert!(r.forget("dev-win-E").is_err(), "forgotten once");
    }

    #[test]
    fn unplugging_keeps_the_catalog_and_marks_it_offline() {
        let mut r = CatalogRegistry::default();
        r.reconcile(&[vol("win-D", "Orange WD 4TB", VolumeStatus::Indexed)], 100);
        let (gone, _) = r.reconcile(&[], 200);

        assert_eq!(gone, vec!["dev-win-D"]);
        let c = &r.catalogs["dev-win-D"];
        assert!(!c.online, "the device is gone");
        assert_eq!(c.name, "Orange WD 4TB", "but it keeps its name");
        assert_eq!(c.last_seen_ms, 100, "and when we last saw it");
    }

    #[test]
    fn going_offline_is_reported_once_not_on_every_poll() {
        let mut r = CatalogRegistry::default();
        r.reconcile(&[vol("win-D", "D", VolumeStatus::Indexed)], 100);
        assert_eq!(r.reconcile(&[], 200).0.len(), 1);
        assert!(
            r.reconcile(&[], 300).0.is_empty(),
            "already-offline catalogs are not a new transition"
        );
    }

    #[test]
    fn a_different_drive_inheriting_the_letter_is_a_different_catalog() {
        // The failure this whole split exists to prevent. "Orange" is
        // indexed at E:; it is unplugged and a different drive takes E:.
        // Keying on the letter renamed Orange's catalog to "Blue Backup"
        // and marked it online, so every one of Orange's rows badged as
        // Blue — and `volume:orange` returned Blue's files.
        let mut r = CatalogRegistry::default();
        r.reconcile(
            &[vol_on(
                "win-E",
                "wvol-aaaa",
                "Orange WD 4TB",
                VolumeStatus::Indexed,
            )],
            100,
        );
        r.reconcile(
            &[vol_on(
                "win-E",
                "wvol-bbbb",
                "Blue Backup",
                VolumeStatus::Indexed,
            )],
            200,
        );

        assert_eq!(r.catalogs.len(), 2, "two devices, two catalogs");
        assert_eq!(r.badge("wvol-aaaa"), Some(("Orange WD 4TB", true)));
        assert_eq!(r.badge("wvol-bbbb"), Some(("Blue Backup", false)));
        assert_eq!(r.resolve_filter("orange"), vec!["wvol-aaaa"]);
    }

    #[test]
    fn the_same_drive_on_a_new_letter_stays_one_catalog() {
        let mut r = CatalogRegistry::default();
        r.reconcile(
            &[vol_on(
                "win-E",
                "wvol-aaaa",
                "Orange WD 4TB",
                VolumeStatus::Indexed,
            )],
            100,
        );
        r.reconcile(&[], 200);
        // Same device, different letter.
        r.reconcile(
            &[vol_on(
                "win-F",
                "wvol-aaaa",
                "Orange WD 4TB",
                VolumeStatus::Indexed,
            )],
            300,
        );

        assert_eq!(r.catalogs.len(), 1, "one device is one catalog");
        assert_eq!(r.badge("wvol-aaaa"), Some(("Orange WD 4TB", false)));
        assert_eq!(r.catalogs["wvol-aaaa"].first_seen_ms, 100);
    }

    #[test]
    fn a_platform_that_cannot_identify_the_device_falls_back_to_the_mount() {
        let mut r = CatalogRegistry::default();
        r.reconcile(
            &[vol_on("lin-_mnt_x", "", "Stick", VolumeStatus::Indexed)],
            100,
        );
        assert_eq!(r.badge("lin-_mnt_x"), Some(("Stick", false)));
    }

    #[test]
    fn replugging_brings_the_same_catalog_back_online() {
        let mut r = CatalogRegistry::default();
        r.reconcile(&[vol("win-D", "Orange WD 4TB", VolumeStatus::Indexed)], 100);
        r.reconcile(&[], 200);
        // Removable media routinely comes back on a different letter or
        // mount point; the id is what keeps it the same catalog.
        let mut back = vol("win-D", "Orange WD 4TB", VolumeStatus::Indexed);
        back.mount_point = "/mnt/elsewhere".into();
        r.reconcile(&[back], 300);

        assert_eq!(r.catalogs.len(), 1, "not a second catalog for one device");
        let c = &r.catalogs["dev-win-D"];
        assert!(c.online);
        assert_eq!(c.mount_point, "/mnt/elsewhere");
        assert_eq!(c.first_seen_ms, 100, "still the device we met first");
    }

    #[test]
    fn a_mounted_but_unreadable_volume_is_not_evidence_the_device_is_present() {
        let mut r = CatalogRegistry::default();
        r.reconcile(&[vol("win-E", "Card Reader", VolumeStatus::Indexed)], 100);
        r.reconcile(&[vol("win-E", "Card Reader", VolumeStatus::Offline)], 200);
        assert!(!r.catalogs["dev-win-E"].online);
    }

    #[test]
    fn an_unlabelled_device_adopts_a_label_when_it_reports_one() {
        let mut r = CatalogRegistry::default();
        r.reconcile(&[vol("win-D", "", VolumeStatus::Indexed)], 100);
        // With no label to show, the catalog is named after its key.
        assert_eq!(r.catalogs["dev-win-D"].name, "dev-win-D");
        r.reconcile(&[vol("win-D", "Orange WD 4TB", VolumeStatus::Indexed)], 200);
        assert_eq!(r.catalogs["dev-win-D"].name, "Orange WD 4TB");
    }

    #[test]
    fn badges_mark_only_the_detached_devices() {
        let mut r = CatalogRegistry::default();
        r.reconcile(
            &[
                vol("win-C", "System", VolumeStatus::Indexed),
                vol("win-D", "Orange WD 4TB", VolumeStatus::Indexed),
            ],
            100,
        );
        r.reconcile(&[vol("win-C", "System", VolumeStatus::Indexed)], 200);

        assert_eq!(r.badge("dev-win-C"), Some(("System", false)));
        assert_eq!(r.badge("dev-win-D"), Some(("Orange WD 4TB", true)));
        assert_eq!(r.badge("dev-win-Z"), None, "an unknown volume has no badge");
        assert_eq!(r.badge(""), None, "rows indexed before M14 have no badge");
    }

    #[test]
    fn volume_filter_matches_a_catalog_by_part_of_its_name() {
        let mut r = CatalogRegistry::default();
        r.reconcile(
            &[
                vol("win-D", "Orange WD 4TB", VolumeStatus::Indexed),
                vol("win-E", "Blue Backup", VolumeStatus::Indexed),
            ],
            100,
        );
        assert_eq!(r.resolve_filter("orange"), vec!["dev-win-D"]);
        assert_eq!(r.resolve_filter("ORANGE"), vec!["dev-win-D"]);
        assert_eq!(r.resolve_filter("dev-win-E"), vec!["dev-win-E"]);
        assert!(r.resolve_filter("nothing").is_empty());
        assert!(r.resolve_filter("  ").is_empty());
    }
}
