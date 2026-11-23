//! Build 8 (TASK-043 to TASK-047): what a person adds to their files: tags,
//! a note, places in collections.
//!
//! ⛔ The one thing in the app that cannot be rebuilt from the disk. So it
//! lives in a file of its own beside the index ([`FILE_NAME`]), never in the
//! person's files; it is written whole to a temporary file and renamed into
//! place, so an interrupted write never leaves half of one; a file that
//! cannot be read is set aside, never written over; and every rename the
//! index applies carries it along ([`crate::Index`]'s `apply_rename`).
//!
//! Keyed by path, compared without regard to case on Windows (as the file
//! system compares them). A file that is deleted keeps what it carried: Undo
//! can bring it back, and an unplugged drive's files are only away.

use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;

use parking_lot::RwLock;
use serde::{Deserialize, Serialize};

/// The store's file, beside the index.
pub const FILE_NAME: &str = "annotations.json";
/// The longest tag, in characters.
pub const MAX_TAG_CHARS: usize = 64;
/// The longest note, in characters.
pub const MAX_NOTE_CHARS: usize = 4_096;
/// The longest collection name, in characters.
pub const MAX_COLLECTION_CHARS: usize = 128;
/// The most files one edit takes.
pub const MAX_PATHS: usize = 10_000;

#[derive(Debug, thiserror::Error)]
pub enum AnnotationError {
    /// What was asked for is not allowed; the message says why.
    #[error("{0}")]
    Invalid(String),
    /// The store's file is there but could not be read, so nothing is
    /// written over it: the message says what happened.
    #[error("{0}")]
    Unavailable(String),
    #[error("writing {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
}

/// What one file carries.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileNotes {
    /// The path as last given; the map's key folds it where paths do.
    pub path: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub note: String,
}

/// Everything in the store, as one value: a search reads a snapshot of it
/// once, never a lock per row.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Annotations {
    #[serde(default)]
    files: BTreeMap<String, FileNotes>,
    /// Collection name → its files' paths, in the order they were added.
    #[serde(default)]
    collections: BTreeMap<String, Vec<String>>,
}

/// The map key for `path`: folded on Windows, whose paths ignore case.
fn key(path: &str) -> String {
    if cfg!(windows) {
        path.to_lowercase()
    } else {
        path.to_string()
    }
}

fn same_component(a: &OsStr, b: &OsStr) -> bool {
    a == b
        || (cfg!(windows)
            && a.to_string_lossy().to_lowercase() == b.to_string_lossy().to_lowercase())
}

/// `path` moved from under `old` to under `new`, or `None` when it is not
/// `old` or inside it. Component by component, so `C:\a\bc` is never taken
/// for something inside `C:\a\b`.
fn rebase(path: &str, old: &Path, new: &Path) -> Option<String> {
    let mut rest = Path::new(path).components();
    for want in old.components() {
        let got = rest.next()?;
        if !same_component(got.as_os_str(), want.as_os_str()) {
            return None;
        }
    }
    let tail: PathBuf = rest.filter(|c| !matches!(c, Component::CurDir)).collect();
    Some(if tail.as_os_str().is_empty() {
        new.to_string_lossy().into_owned()
    } else {
        new.join(tail).to_string_lossy().into_owned()
    })
}

impl Annotations {
    fn entry(&self, path: &str) -> Option<&FileNotes> {
        self.files.get(&key(path))
    }

    /// The file's tags, as first typed.
    pub fn tags(&self, path: &str) -> &[String] {
        self.entry(path).map_or(&[], |e| &e.tags)
    }

    /// The file's note, or `""`.
    pub fn note(&self, path: &str) -> &str {
        self.entry(path).map_or("", |e| &e.note)
    }

    /// Whether the file carries `label`, compared without regard to case.
    pub fn has_tag(&self, path: &str, label: &str) -> bool {
        let label = label.to_lowercase();
        self.tags(path).iter().any(|t| t.to_lowercase() == label)
    }

    /// Whether the file's note holds `needle`, compared without regard to case.
    pub fn note_contains(&self, path: &str, needle: &str) -> bool {
        let note = self.note(path);
        !note.is_empty() && note.to_lowercase().contains(&needle.to_lowercase())
    }

    /// The collection's own name and files, found without regard to case.
    fn find_collection(&self, name: &str) -> Option<(&String, &Vec<String>)> {
        let lower = name.to_lowercase();
        self.collections
            .iter()
            .find(|(n, _)| n.to_lowercase() == lower)
    }

    /// Whether the file is in the collection named `name`.
    pub fn in_collection(&self, path: &str, name: &str) -> bool {
        let k = key(path);
        self.find_collection(name)
            .is_some_and(|(_, paths)| paths.iter().any(|p| key(p) == k))
    }

    /// The collections the file is in, by name.
    pub fn collections_of(&self, path: &str) -> Vec<String> {
        let k = key(path);
        self.collections
            .iter()
            .filter(|(_, paths)| paths.iter().any(|p| key(p) == k))
            .map(|(n, _)| n.clone())
            .collect()
    }

    /// Every collection, by name, with how many files it holds.
    pub fn collections(&self) -> Vec<(String, usize)> {
        self.collections
            .iter()
            .map(|(n, p)| (n.clone(), p.len()))
            .collect()
    }

    /// The paths in the collection named `name`, if there is one.
    pub fn collection(&self, name: &str) -> Option<&[String]> {
        self.find_collection(name).map(|(_, p)| p.as_slice())
    }

    /// Every tag in use, as first typed, with how many files carry it.
    pub fn tag_counts(&self) -> Vec<(String, usize)> {
        let mut counts: BTreeMap<String, (String, usize)> = BTreeMap::new();
        for tag in self.files.values().flat_map(|e| &e.tags) {
            counts
                .entry(tag.to_lowercase())
                .or_insert_with(|| (tag.clone(), 0))
                .1 += 1;
        }
        counts.into_values().collect()
    }

    /// Whether anything at all is stored.
    pub fn is_empty(&self) -> bool {
        self.files.is_empty() && self.collections.is_empty()
    }

    fn entry_mut(&mut self, path: &str) -> &mut FileNotes {
        let e = self.files.entry(key(path)).or_default();
        e.path = path.to_string();
        e
    }

    /// Drop an entry that carries nothing any more.
    fn tidy(&mut self, path: &str) {
        let k = key(path);
        if self
            .files
            .get(&k)
            .is_some_and(|e| e.tags.is_empty() && e.note.is_empty())
        {
            self.files.remove(&k);
        }
    }

    fn rename(&mut self, old: &Path, new: &Path) -> bool {
        let moved: Vec<(String, String)> = self
            .files
            .iter()
            .filter_map(|(k, e)| rebase(&e.path, old, new).map(|to| (k.clone(), to)))
            .collect();
        let mut changed = !moved.is_empty();
        for (k, to) in moved {
            if let Some(mut e) = self.files.remove(&k) {
                e.path = to.clone();
                self.files.insert(key(&to), e);
            }
        }
        for paths in self.collections.values_mut() {
            for p in paths.iter_mut() {
                if let Some(to) = rebase(p, old, new) {
                    *p = to;
                    changed = true;
                }
            }
            let mut seen = std::collections::HashSet::new();
            paths.retain(|p| seen.insert(key(p)));
        }
        changed
    }
}

fn check_paths(paths: &[String]) -> Result<(), AnnotationError> {
    if paths.is_empty() {
        return Err(AnnotationError::Invalid("no file given".into()));
    }
    if paths.len() > MAX_PATHS {
        return Err(AnnotationError::Invalid(format!(
            "at most {MAX_PATHS} files at once"
        )));
    }
    if paths.iter().any(|p| p.trim().is_empty()) {
        return Err(AnnotationError::Invalid("an empty path".into()));
    }
    Ok(())
}

/// A label (a tag, a collection's name) trimmed, and refused when it is
/// empty, too long or holds a control character.
pub(crate) fn label(raw: &str, what: &str, max: usize) -> Result<String, AnnotationError> {
    let t = raw.trim();
    if t.is_empty() {
        return Err(AnnotationError::Invalid(format!("an empty {what}")));
    }
    if t.chars().count() > max {
        return Err(AnnotationError::Invalid(format!(
            "a {what} is at most {max} characters"
        )));
    }
    if t.chars().any(char::is_control) {
        return Err(AnnotationError::Invalid(format!(
            "a {what} cannot hold a control character"
        )));
    }
    // A double quote would close the search that finds it (`tag:"…"`).
    if t.contains('"') {
        return Err(AnnotationError::Invalid(format!(
            "a {what} cannot hold a double quote"
        )));
    }
    Ok(t.to_string())
}

/// The store: the snapshot searches read, and the edits that replace it.
pub struct AnnotationStore {
    path: PathBuf,
    data: RwLock<Arc<Annotations>>,
    /// Why every edit is refused, when the file is there but could not be
    /// read (or, unreadable, could not be set aside): an edit would write a
    /// fresh file over the person's (Build 8's review, slice A).
    refused: Option<String>,
}

impl AnnotationStore {
    /// Open the store at `path`. A missing file is an empty store. A file
    /// whose content cannot be read is set aside beside it
    /// (`.unreadable-<ms>`) and the store starts empty. A file that cannot
    /// be read at all, or set aside, leaves the store refusing every edit,
    /// so nothing is ever written over it.
    pub fn open(path: &Path) -> Self {
        let (data, refused) = match std::fs::read(path) {
            Ok(bytes) => match serde_json::from_slice::<Annotations>(&bytes) {
                Ok(data) => (data, None),
                Err(e) => {
                    let ms = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map(|d| d.as_millis())
                        .unwrap_or(0);
                    let aside = path.with_extension(format!("json.unreadable-{ms}"));
                    tracing::error!(error = %e, aside = %aside.display(), "annotations: unreadable, set aside");
                    match std::fs::rename(path, &aside) {
                        Ok(()) => (Annotations::default(), None),
                        Err(why) => (
                            Annotations::default(),
                            Some(format!(
                                "{} could not be read, nor set aside ({why})",
                                path.display()
                            )),
                        ),
                    }
                }
            },
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (Annotations::default(), None),
            Err(e) => {
                tracing::error!(error = %e, path = %path.display(), "annotations: could not be read");
                (
                    Annotations::default(),
                    Some(format!("{} could not be read ({e})", path.display())),
                )
            }
        };
        Self {
            path: path.to_path_buf(),
            data: RwLock::new(Arc::new(data)),
            refused,
        }
    }

    /// What a search reads: one snapshot, taken once.
    pub fn snapshot(&self) -> Arc<Annotations> {
        self.data.read().clone()
    }

    /// Apply `edit` to a copy, write the copy when it changed anything, and
    /// only then make it the store's. Held under the write lock throughout,
    /// so two edits never lose one another.
    fn update(
        &self,
        edit: impl FnOnce(&mut Annotations) -> Result<bool, AnnotationError>,
    ) -> Result<bool, AnnotationError> {
        if let Some(why) = &self.refused {
            return Err(AnnotationError::Unavailable(why.clone()));
        }
        let mut guard = self.data.write();
        let mut next = (**guard).clone();
        if !edit(&mut next)? {
            return Ok(false);
        }
        self.write(&next)?;
        *guard = Arc::new(next);
        Ok(true)
    }

    fn write(&self, data: &Annotations) -> Result<(), AnnotationError> {
        let io = |source| AnnotationError::Io {
            path: self.path.clone(),
            source,
        };
        let bytes = serde_json::to_vec_pretty(data).map_err(|e| io(std::io::Error::other(e)))?;
        let tmp = self.path.with_extension("json.tmp");
        {
            use std::io::Write;
            let mut f = std::fs::File::create(&tmp).map_err(io)?;
            f.write_all(&bytes).map_err(io)?;
            f.sync_all().map_err(io)?;
        }
        std::fs::rename(&tmp, &self.path).map_err(io)
    }

    /// Add `add` to every file in `paths` and take `remove` away (a tag
    /// already there, in any case, is not added twice).
    pub fn edit_tags(
        &self,
        paths: &[String],
        add: &[String],
        remove: &[String],
    ) -> Result<(), AnnotationError> {
        check_paths(paths)?;
        let add: Vec<String> = add
            .iter()
            .map(|t| label(t, "tag", MAX_TAG_CHARS))
            .collect::<Result<_, _>>()?;
        let remove: Vec<String> = remove.iter().map(|t| t.trim().to_lowercase()).collect();
        self.update(|data| {
            let mut changed = false;
            for path in paths {
                let e = data.entry_mut(path);
                let before = e.tags.len();
                e.tags.retain(|t| !remove.contains(&t.to_lowercase()));
                changed |= e.tags.len() != before;
                for tag in &add {
                    if !e
                        .tags
                        .iter()
                        .any(|t| t.to_lowercase() == tag.to_lowercase())
                    {
                        e.tags.push(tag.clone());
                        changed = true;
                    }
                }
                data.tidy(path);
            }
            Ok(changed)
        })
        .map(|_| ())
    }

    /// Set the file's note; an empty one takes it away.
    pub fn set_note(&self, path: &str, note: &str) -> Result<(), AnnotationError> {
        check_paths(&[path.to_string()])?;
        if note.chars().count() > MAX_NOTE_CHARS {
            return Err(AnnotationError::Invalid(format!(
                "a note is at most {MAX_NOTE_CHARS} characters"
            )));
        }
        let note = note.trim_end().to_string();
        self.update(|data| {
            if data.note(path) == note {
                return Ok(false);
            }
            data.entry_mut(path).note = note;
            data.tidy(path);
            Ok(true)
        })
        .map(|_| ())
    }

    /// Add `paths` to the collection `name`, making it if it is new.
    pub fn collection_add(&self, name: &str, paths: &[String]) -> Result<(), AnnotationError> {
        check_paths(paths)?;
        let name = label(name, "collection name", MAX_COLLECTION_CHARS)?;
        self.update(|data| {
            let own = data
                .find_collection(&name)
                .map(|(n, _)| n.clone())
                .unwrap_or(name);
            let list = data.collections.entry(own).or_default();
            let mut changed = list.is_empty();
            for p in paths {
                if !list.iter().any(|q| key(q) == key(p)) {
                    list.push(p.clone());
                    changed = true;
                }
            }
            Ok(changed)
        })
        .map(|_| ())
    }

    /// Take `paths` out of the collection `name` (the collection stays, even empty).
    pub fn collection_remove(&self, name: &str, paths: &[String]) -> Result<(), AnnotationError> {
        check_paths(paths)?;
        let keys: Vec<String> = paths.iter().map(|p| key(p)).collect();
        self.update(|data| {
            let Some(own) = data.find_collection(name).map(|(n, _)| n.clone()) else {
                return Err(AnnotationError::Invalid(format!(
                    "no collection named {name}"
                )));
            };
            let list = data.collections.get_mut(&own).expect("found above");
            let before = list.len();
            list.retain(|p| !keys.contains(&key(p)));
            Ok(list.len() != before)
        })
        .map(|_| ())
    }

    /// Rename a collection; refused when another already has the new name.
    pub fn collection_rename(&self, from: &str, to: &str) -> Result<(), AnnotationError> {
        let to = label(to, "collection name", MAX_COLLECTION_CHARS)?;
        self.update(|data| {
            let Some(own) = data.find_collection(from).map(|(n, _)| n.clone()) else {
                return Err(AnnotationError::Invalid(format!(
                    "no collection named {from}"
                )));
            };
            if own == to {
                return Ok(false);
            }
            if data
                .find_collection(&to)
                .is_some_and(|(n, _)| n.to_lowercase() != own.to_lowercase())
            {
                return Err(AnnotationError::Invalid(format!(
                    "a collection named {to} already exists"
                )));
            }
            let paths = data.collections.remove(&own).expect("found above");
            data.collections.insert(to, paths);
            Ok(true)
        })
        .map(|_| ())
    }

    /// Delete a collection. Its files are untouched: a collection only lists them.
    pub fn collection_delete(&self, name: &str) -> Result<(), AnnotationError> {
        self.update(|data| {
            let Some(own) = data.find_collection(name).map(|(n, _)| n.clone()) else {
                return Ok(false);
            };
            data.collections.remove(&own);
            Ok(true)
        })
        .map(|_| ())
    }

    /// Carry everything at `old`, or inside it, to `new`. Returns whether
    /// anything moved.
    pub fn rename(&self, old: &Path, new: &Path) -> Result<bool, AnnotationError> {
        // A rename that touches nothing annotated is the common case: it
        // costs a read lock, never a copy or a write.
        let snapshot = self.snapshot();
        let touches = snapshot
            .files
            .values()
            .any(|e| rebase(&e.path, old, new).is_some())
            || snapshot
                .collections
                .values()
                .flatten()
                .any(|p| rebase(p, old, new).is_some());
        if !touches {
            return Ok(false);
        }
        self.update(|data| Ok(data.rename(old, new)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn store() -> (tempfile::TempDir, AnnotationStore) {
        let dir = tempfile::tempdir().unwrap();
        let s = AnnotationStore::open(&dir.path().join(FILE_NAME));
        (dir, s)
    }

    fn p(s: &str) -> String {
        if cfg!(windows) {
            format!(r"C:\files\{}", s.replace('/', "\\"))
        } else {
            format!("/files/{s}")
        }
    }

    #[test]
    fn a_tag_is_found_without_regard_to_case_and_kept_as_first_typed() {
        let (_d, s) = store();
        s.edit_tags(&[p("a.txt")], &["Work".into()], &[]).unwrap();
        s.edit_tags(&[p("a.txt")], &["work".into(), " urgent ".into()], &[])
            .unwrap();
        let a = s.snapshot();
        assert_eq!(a.tags(&p("a.txt")), ["Work", "urgent"]);
        assert!(a.has_tag(&p("a.txt"), "WORK"));
        assert!(!a.has_tag(&p("b.txt"), "work"));
        assert_eq!(a.tag_counts(), [("urgent".into(), 1), ("Work".into(), 1)]);
    }

    #[test]
    fn taking_the_last_tag_away_leaves_nothing_behind() {
        let (_d, s) = store();
        s.edit_tags(&[p("a.txt")], &["work".into()], &[]).unwrap();
        s.edit_tags(&[p("a.txt")], &[], &["WORK".into()]).unwrap();
        assert!(s.snapshot().is_empty());
    }

    #[test]
    fn what_cannot_be_a_tag_a_note_or_a_name_is_refused() {
        let (_d, s) = store();
        assert!(s.edit_tags(&[p("a.txt")], &["  ".into()], &[]).is_err());
        assert!(
            s.edit_tags(&[p("a.txt")], &["x".repeat(MAX_TAG_CHARS + 1)], &[])
                .is_err()
        );
        assert!(
            s.edit_tags(&[p("a.txt")], &["a\u{7}b".into()], &[])
                .is_err()
        );
        assert!(s.edit_tags(&[], &["work".into()], &[]).is_err());
        assert!(
            s.set_note(&p("a.txt"), &"n".repeat(MAX_NOTE_CHARS + 1))
                .is_err()
        );
        assert!(s.collection_add(" ", &[p("a.txt")]).is_err());
        // A double quote would close the search that finds it (`tag:"…"`).
        assert!(
            s.edit_tags(&[p("a.txt")], &["say \"hi\"".into()], &[])
                .is_err()
        );
        assert!(s.collection_add("the \"best\"", &[p("a.txt")]).is_err());
        assert!(s.snapshot().is_empty());
    }

    #[test]
    fn a_note_is_kept_and_an_empty_one_takes_it_away() {
        let (_d, s) = store();
        s.set_note(&p("a.txt"), "Sent to the printer on Friday.")
            .unwrap();
        let a = s.snapshot();
        assert_eq!(a.note(&p("a.txt")), "Sent to the printer on Friday.");
        assert!(a.note_contains(&p("a.txt"), "PRINTER"));
        assert!(!a.note_contains(&p("a.txt"), "scanner"));
        s.set_note(&p("a.txt"), "").unwrap();
        assert!(s.snapshot().is_empty());
    }

    #[test]
    fn collections_add_remove_rename_and_delete() {
        let (_d, s) = store();
        s.collection_add("Taxes 2026", &[p("a.pdf"), p("b.pdf")])
            .unwrap();
        s.collection_add("taxes 2026", &[p("b.pdf"), p("c.pdf")])
            .unwrap();
        let a = s.snapshot();
        assert_eq!(a.collections(), [("Taxes 2026".into(), 3)]);
        assert!(a.in_collection(&p("c.pdf"), "TAXES 2026"));
        s.collection_remove("Taxes 2026", &[p("a.pdf")]).unwrap();
        s.collection_rename("Taxes 2026", "Filed").unwrap();
        let a = s.snapshot();
        assert_eq!(a.collection("filed").unwrap(), [p("b.pdf"), p("c.pdf")]);
        assert!(a.collection("Taxes 2026").is_none());
        s.collection_add("Other", &[p("d.pdf")]).unwrap();
        assert!(
            s.collection_rename("Other", "filed").is_err(),
            "two collections, one name"
        );
        s.collection_delete("Filed").unwrap();
        assert_eq!(s.snapshot().collections(), [("Other".into(), 1)]);
    }

    /// ⛔ Tags follow a file through a rename the journal reports, and a
    /// folder's rename carries everything under it.
    #[test]
    fn a_rename_carries_a_file_and_a_folder_carries_what_is_inside_it() {
        let (_d, s) = store();
        s.edit_tags(
            &[p("docs/a.txt"), p("docs/sub/b.txt"), p("docsx/c.txt")],
            &["work".into()],
            &[],
        )
        .unwrap();
        s.set_note(&p("docs/a.txt"), "first").unwrap();
        s.collection_add("Keep", &[p("docs/sub/b.txt")]).unwrap();

        assert!(
            s.rename(Path::new(&p("docs/a.txt")), Path::new(&p("docs/a2.txt")))
                .unwrap()
        );
        assert!(
            s.rename(Path::new(&p("docs")), Path::new(&p("papers")))
                .unwrap()
        );
        let a = s.snapshot();
        assert!(a.has_tag(&p("papers/a2.txt"), "work"));
        assert_eq!(a.note(&p("papers/a2.txt")), "first");
        assert!(a.has_tag(&p("papers/sub/b.txt"), "work"));
        assert!(a.in_collection(&p("papers/sub/b.txt"), "Keep"));
        // `docsx` only begins with the same letters: it is not inside `docs`.
        assert!(a.has_tag(&p("docsx/c.txt"), "work"));
        assert!(a.tags(&p("docs/a.txt")).is_empty());
        // Nothing annotated: nothing to carry, nothing written.
        assert!(
            !s.rename(Path::new(&p("elsewhere")), Path::new(&p("moved")))
                .unwrap()
        );
    }

    #[test]
    fn what_is_written_is_there_when_the_store_opens_again() {
        let (d, s) = store();
        s.edit_tags(&[p("a.txt")], &["work".into()], &[]).unwrap();
        s.set_note(&p("a.txt"), "kept").unwrap();
        s.collection_add("Keep", &[p("a.txt")]).unwrap();
        drop(s);
        let again = AnnotationStore::open(&d.path().join(FILE_NAME));
        let a = again.snapshot();
        assert!(a.has_tag(&p("a.txt"), "work"));
        assert_eq!(a.note(&p("a.txt")), "kept");
        assert!(a.in_collection(&p("a.txt"), "keep"));
        assert!(!d.path().join("annotations.json.tmp").exists());
    }

    /// ⛔ Build 8's review, slice A: a store that is there but cannot be read
    /// (held by another program at start, a permission) is not an empty one.
    /// Every edit is refused, saying why, and nothing is written over it.
    #[test]
    fn a_store_that_cannot_be_read_refuses_every_edit_and_is_left_alone() {
        let d = tempfile::tempdir().unwrap();
        let file = d.path().join(FILE_NAME);
        // A folder where the file should be: it can be neither read nor replaced.
        std::fs::create_dir(&file).unwrap();
        std::fs::write(file.join("inside"), b"kept").unwrap();
        let s = AnnotationStore::open(&file);
        let err = s
            .edit_tags(&[p("a.txt")], &["work".into()], &[])
            .unwrap_err();
        assert!(err.to_string().contains("could not be read"), "{err}");
        assert!(s.set_note(&p("a.txt"), "x").is_err());
        assert!(s.collection_add("Keep", &[p("a.txt")]).is_err());
        assert!(s.rename(Path::new(&p("a")), Path::new(&p("b"))).is_ok());
        assert_eq!(std::fs::read(file.join("inside")).unwrap(), b"kept");
    }

    /// ⛔ A store that cannot be read is set aside, never written over: the
    /// one copy of what a person typed is not lost to a bad byte.
    #[test]
    fn an_unreadable_store_is_set_aside_not_written_over() {
        let d = tempfile::tempdir().unwrap();
        let file = d.path().join(FILE_NAME);
        std::fs::write(&file, b"{ \"files\": { broken").unwrap();
        let s = AnnotationStore::open(&file);
        assert!(s.snapshot().is_empty());
        s.edit_tags(&[p("a.txt")], &["new".into()], &[]).unwrap();
        let aside: Vec<_> = std::fs::read_dir(d.path())
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_name().to_string_lossy().contains(".unreadable-"))
            .collect();
        assert_eq!(aside.len(), 1);
        assert_eq!(
            std::fs::read(aside[0].path()).unwrap(),
            b"{ \"files\": { broken"
        );
    }

    #[cfg(windows)]
    #[test]
    fn on_windows_a_path_is_the_same_file_in_any_case() {
        let (_d, s) = store();
        s.edit_tags(&[r"C:\Files\Report.PDF".to_string()], &["work".into()], &[])
            .unwrap();
        assert!(s.snapshot().has_tag(r"c:\files\report.pdf", "work"));
        assert!(
            s.rename(Path::new(r"c:\FILES"), Path::new(r"C:\Archive"))
                .unwrap()
        );
        assert!(s.snapshot().has_tag(r"C:\Archive\Report.PDF", "work"));
    }
}
