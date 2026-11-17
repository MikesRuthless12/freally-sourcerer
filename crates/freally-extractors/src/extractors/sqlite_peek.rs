//! SRC-N15 — the content half of the SQLite peek.
//!
//! The schema — table names, column names, row counts — is metadata and
//! lives in `freally-properties` as `table-names:` and friends. What is
//! here is the part SRC-N15 puts behind a switch: **optionally the first
//! N rows of text columns, off by default.**
//!
//! Off by default is the whole design. A `.db` in a user's Downloads
//! folder is somebody's application data — a browser history, a chat
//! log, a password manager's vault — and indexing its rows into a
//! full-text store is a decision only its owner can make. With the
//! toggle off this extractor still contributes the schema, so
//! `content:sqlite_sequence` finds databases without any row ever being
//! read.

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use crate::sink::TextSink;
use crate::{ExtractError, ExtractionStats, Extractor, ExtractorId};

/// Rows read across the whole file when the peek is on.
pub const DEFAULT_MAX_ROWS: usize = 200;

/// Characters kept from one row.
pub const DEFAULT_MAX_ROW_CHARS: usize = 512;

/// Wall-clock ceiling on the queries this runs. A database on a network
/// share, or one whose page cache is cold, must not hold the extraction
/// worker open.
const TIME_BUDGET: std::time::Duration = std::time::Duration::from_millis(1_500);

#[derive(Debug, Clone)]
pub struct SqlitePeekExtractor {
    /// SRC-N15's switch. `false` ships.
    ///
    /// Shared rather than owned: the pipeline is built once at daemon
    /// start, and the user can flip this in Settings at any time. A
    /// plain `bool` here would mean the setting only took effect on the
    /// next launch — or, as it did before this was wired, never.
    pub row_peek: Arc<AtomicBool>,
    pub max_rows: usize,
    pub max_row_chars: usize,
}

impl Default for SqlitePeekExtractor {
    fn default() -> Self {
        Self {
            row_peek: Arc::new(AtomicBool::new(false)),
            max_rows: DEFAULT_MAX_ROWS,
            max_row_chars: DEFAULT_MAX_ROW_CHARS,
        }
    }
}

impl SqlitePeekExtractor {
    /// Take the switch from the caller, so flipping it later reaches
    /// this extractor without rebuilding the pipeline.
    pub fn with_shared_row_peek(row_peek: Arc<AtomicBool>) -> Self {
        Self {
            row_peek,
            ..Self::default()
        }
    }

    /// Turn the row peek on for the life of this extractor. Tests and
    /// one-shot callers; the daemon uses
    /// [`with_shared_row_peek`](Self::with_shared_row_peek).
    pub fn with_row_peek() -> Self {
        Self {
            row_peek: Arc::new(AtomicBool::new(true)),
            ..Self::default()
        }
    }

    fn claims(path: &Path, magic: &[u8]) -> bool {
        if magic.starts_with(b"SQLite format 3\0") {
            return true;
        }
        // The magic is authoritative, but the dispatcher only reads a
        // short head and an empty database still has the extension.
        //
        // The extension list is the property lens's, not a second copy:
        // the two had already drifted by one (`.mht`) when they were
        // separate, and a format this extractor declines falls through
        // to the plain-text extractor, which indexes it as mojibake.
        path.extension()
            .and_then(|s| s.to_str())
            .and_then(freally_properties::format_for_ext)
            .is_some_and(|f| f == freally_properties::Format::Sqlite)
    }
}

impl Extractor for SqlitePeekExtractor {
    fn id(&self) -> ExtractorId {
        ExtractorId::new("sqlite-peek")
    }

    fn matches(&self, path: &Path, magic: &[u8]) -> bool {
        Self::claims(path, magic)
    }

    fn extract(&self, path: &Path, sink: &mut TextSink) -> Result<ExtractionStats, ExtractError> {
        let bytes_in = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
        let deadline = Instant::now() + TIME_BUDGET;

        // Schema first, and always: the same read the property lens
        // makes, reused rather than repeated.
        let props = freally_properties::extract_with_opts(
            path,
            &freally_properties::ExtractOpts {
                deadline: Some(deadline),
            },
        )
        .map_err(|e| ExtractError::Malformed(e.to_string()))?;

        let mut wrote = false;
        for id in [
            freally_properties::PropertyId::TableNames,
            freally_properties::PropertyId::ColumnNames,
        ] {
            if let Some(v) = props.get(id) {
                let line = format!("{}: {}", id.key(), v);
                sink.push_str(&super::util::sanitize_inline(&line))
                    .and_then(|_| sink.push_str("\n"))
                    .map_err(|_| ExtractError::OutputTooLarge { cap: sink.cap() })?;
                wrote = true;
            }
        }
        if !wrote {
            return Err(ExtractError::Malformed(
                "no tables — not a readable database".into(),
            ));
        }

        if self.row_peek.load(Ordering::Relaxed) {
            if sink.is_cancelled() {
                return Err(ExtractError::Cancelled);
            }
            let rows = freally_properties::sqlite_peek_rows(
                path,
                self.max_rows,
                self.max_row_chars,
                Some(deadline),
            )
            .map_err(|e| ExtractError::Malformed(e.to_string()))?;
            for row in rows {
                if sink.is_cancelled() {
                    return Err(ExtractError::Cancelled);
                }
                sink.push_str(&super::util::sanitize_inline(&row))
                    .and_then(|_| sink.push_str("\n"))
                    .map_err(|_| ExtractError::OutputTooLarge { cap: sink.cap() })?;
            }
        }

        Ok(ExtractionStats {
            bytes_in,
            bytes_out: sink.len() as u64,
            ..Default::default()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    fn make_db(path: &Path) {
        let conn = rusqlite::Connection::open(path).unwrap();
        conn.execute_batch(
            "CREATE TABLE notes (id INTEGER PRIMARY KEY, title TEXT, body TEXT);
             INSERT INTO notes (title, body) VALUES ('first', 'hello world');",
        )
        .unwrap();
    }

    fn run(extractor: &SqlitePeekExtractor, path: &Path) -> String {
        let mut sink = TextSink::new(64 * 1024);
        extractor.extract(path, &mut sink).unwrap();
        String::from_utf8_lossy(sink.as_bytes()).to_string()
    }

    #[test]
    fn schema_is_indexed_and_rows_are_not() {
        let dir = tempdir().unwrap();
        let p = dir.path().join("notes.db");
        make_db(&p);
        let out = run(&SqlitePeekExtractor::default(), &p);
        assert!(out.contains("notes"), "{out}");
        assert!(out.contains("title"), "{out}");
        // The default must not read anyone's data.
        assert!(!out.contains("hello world"), "{out}");
    }

    #[test]
    fn the_toggle_adds_rows() {
        let dir = tempdir().unwrap();
        let p = dir.path().join("notes.db");
        make_db(&p);
        let out = run(&SqlitePeekExtractor::with_row_peek(), &p);
        assert!(out.contains("hello world"), "{out}");
    }

    #[test]
    fn the_shared_switch_turns_row_reading_on_and_off() {
        // Build 5, TASK-016: the indexer hands the pipeline one switch,
        // flipped by Options › Lenses › Properties' database-rows setting
        // (off by default; Privacy Mode keeps it off). The same extractor
        // must follow it both ways, with no new pipeline in between.
        let dir = tempdir().unwrap();
        let p = dir.path().join("notes.db");
        make_db(&p);
        let switch = Arc::new(AtomicBool::new(false));
        let extractor = SqlitePeekExtractor::with_shared_row_peek(switch.clone());
        assert!(
            !run(&extractor, &p).contains("hello world"),
            "read rows while off"
        );
        switch.store(true, Ordering::Relaxed);
        assert!(
            run(&extractor, &p).contains("hello world"),
            "read no rows while on"
        );
        switch.store(false, Ordering::Relaxed);
        assert!(
            !run(&extractor, &p).contains("hello world"),
            "kept reading rows once off again"
        );
    }

    #[test]
    fn claims_by_magic_and_by_extension() {
        let e = SqlitePeekExtractor::default();
        assert!(e.matches(Path::new("x.db"), b""));
        assert!(e.matches(Path::new("no-extension"), b"SQLite format 3\0rest"));
        assert!(!e.matches(Path::new("notes.txt"), b"hello"));
    }

    #[test]
    fn a_file_that_is_not_a_database_is_malformed() {
        let dir = tempdir().unwrap();
        let p = dir.path().join("fake.db");
        std::fs::write(&p, b"not a database").unwrap();
        let mut sink = TextSink::new(1024);
        assert!(matches!(
            SqlitePeekExtractor::default().extract(&p, &mut sink),
            Err(ExtractError::Malformed(_))
        ));
    }
}
