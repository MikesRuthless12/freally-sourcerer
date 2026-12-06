//! Build 13 (TASK-072): each folder rescanned on its schedule (Options › Folders: daily at a
//! time, every few hours, every few minutes, or never).
//!
//! The schedule was saved since Phase 12 and nothing ran it; a network folder, which has no
//! change journal this PC can read, needs it to stay current at all (every 30 minutes unless
//! the person says, the owner's word of 2026-12-05). Once a minute the indexer asks each folder
//! whether it is due, and rescans those that are. A folder counts from the indexer's start, so a
//! start never rescans everything at once (an installed indexer scans every folder at its start
//! anyway).

use std::collections::HashMap;
use std::sync::Weak;
use std::time::Duration;

use freally_rpc::RescanSchedule;

use crate::state::DaemonState;

const MINUTE_MS: i64 = 60_000;
/// The fewest and most minutes between a network folder's rescans: a rescan reads the whole
/// share, so not more often than every five minutes; at least once a day.
pub const MINUTES_RANGE: std::ops::RangeInclusive<u32> = 5..=1440;
/// A network folder's, unless the person says otherwise.
pub const NETWORK_MINUTES: u32 = 30;

/// Whether a folder last scanned at `last_ms` is due at `now_ms` (both Unix milliseconds);
/// `offset_ms` is local time's offset from UTC, for a daily time.
pub fn due(schedule: &RescanSchedule, last_ms: i64, now_ms: i64, offset_ms: i64) -> bool {
    match *schedule {
        RescanSchedule::Never => false,
        RescanSchedule::EveryMinutes { minutes } => {
            let minutes = minutes.clamp(*MINUTES_RANGE.start(), *MINUTES_RANGE.end());
            now_ms - last_ms >= i64::from(minutes) * MINUTE_MS
        }
        RescanSchedule::EveryHours { hours } => {
            now_ms - last_ms >= i64::from(hours.max(1)) * 60 * MINUTE_MS
        }
        RescanSchedule::AtTime { hour, minute } => {
            // Today's time, in local time, as a Unix instant; due once it has passed and the
            // last scan was before it.
            let local_now = now_ms + offset_ms;
            let midnight = local_now - local_now.rem_euclid(24 * 60 * MINUTE_MS);
            let at = midnight
                + (i64::from(hour.min(23)) * 60 + i64::from(minute.min(59))) * MINUTE_MS
                - offset_ms;
            now_ms >= at && last_ms < at
        }
    }
}

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as i64)
}

fn local_offset_ms() -> i64 {
    i64::from(chrono::Local::now().offset().local_minus_utc()) * 1000
}

/// One look at every folder at `now_ms`: each due one rescanned, and counted from now. A folder
/// not seen before counts from now (never rescanned at once). Returns the ids rescanned.
pub async fn tick(
    state: &DaemonState,
    last: &mut HashMap<String, i64>,
    now_ms: i64,
    offset_ms: i64,
) -> Vec<String> {
    let folders = state.folders.read().await.clone();
    last.retain(|id, _| folders.iter().any(|f| &f.id == id));
    let mut rescanned = Vec::new();
    for f in folders {
        let since = *last.entry(f.id.clone()).or_insert(now_ms);
        if due(&f.rescan_schedule, since, now_ms, offset_ms) {
            tracing::info!(id = %f.id, path = %f.path, "rescan: due on its schedule");
            crate::service::scan(state, std::path::Path::new(&f.path));
            last.insert(f.id.clone(), now_ms);
            rescanned.push(f.id);
        }
    }
    rescanned
}

/// The once-a-minute look, for as long as the indexer runs (it holds the state weakly, so it
/// ends with it).
pub fn spawn(state: Weak<DaemonState>) {
    tokio::spawn(async move {
        let mut last = HashMap::new();
        let mut every = tokio::time::interval(Duration::from_secs(60));
        every.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        loop {
            every.tick().await;
            let Some(state) = state.upgrade() else { return };
            tick(&state, &mut last, now_ms(), local_offset_ms()).await;
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOUR: i64 = 60 * MINUTE_MS;

    #[test]
    fn every_few_minutes_and_hours() {
        let every30 = RescanSchedule::EveryMinutes { minutes: 30 };
        assert!(!due(&every30, 0, 29 * MINUTE_MS, 0));
        assert!(due(&every30, 0, 30 * MINUTE_MS, 0));
        // Never more often than every five minutes, whatever a settings file says.
        let every1 = RescanSchedule::EveryMinutes { minutes: 1 };
        assert!(!due(&every1, 0, 4 * MINUTE_MS, 0));
        assert!(due(&every1, 0, 5 * MINUTE_MS, 0));
        let every2h = RescanSchedule::EveryHours { hours: 2 };
        assert!(!due(&every2h, 0, 2 * HOUR - 1, 0));
        assert!(due(&every2h, 0, 2 * HOUR, 0));
        assert!(!due(&RescanSchedule::Never, 0, 1000 * HOUR, 0));
    }

    #[test]
    fn daily_once_its_local_time_has_passed() {
        let at3 = RescanSchedule::AtTime { hour: 3, minute: 0 };
        let day = 24 * HOUR;
        let base = 100 * day; // a midnight, UTC
        // UTC: due after 03:00, once.
        assert!(!due(&at3, base, base + 2 * HOUR, 0));
        assert!(due(&at3, base, base + 3 * HOUR, 0));
        assert!(
            !due(&at3, base + 3 * HOUR, base + 5 * HOUR, 0),
            "once a day"
        );
        assert!(
            due(&at3, base + 3 * HOUR, base + day + 3 * HOUR, 0),
            "and again the next"
        );
        // Five hours behind UTC: 03:00 local is 08:00 UTC.
        let offset = -5 * HOUR;
        assert!(!due(&at3, base, base + 7 * HOUR, offset));
        assert!(due(&at3, base, base + 8 * HOUR, offset));
    }
}
