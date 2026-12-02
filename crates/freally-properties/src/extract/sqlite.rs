//! SRC-N15 — SQLite peek, the property half.
//!
//! Table names, column names and a row count. That is *schema*, which
//! is metadata about the file in exactly the way a PNG's dimensions
//! are, and it answers the question people actually have about a stray
//! `.db`: what is in this thing.
//!
//! The row *contents* are a different matter and live behind a toggle
//! in the content-lens extractor, off by default. Nothing here reads a
//! value out of anyone's database.
//!
//! ## Opening someone else's database safely
//!
//! Three flags, each load-bearing:
//!
//! - `mode=ro` — read-only, so no write is possible even in principle.
//! - `immutable=1` — do not take locks and do not attempt WAL or
//!   journal recovery. Without it, opening a database that another
//!   process has open mid-transaction can *modify* it (rollback), and a
//!   search index must never do that to a file it is merely looking at.
//! - `SQLITE_OPEN_URI` — required for the two above to be read at all.

use std::path::Path;
use std::time::Instant;

use rusqlite::{Connection, OpenFlags};

use crate::error::PropertyError;
use crate::map::PropertyMap;
use crate::registry::PropertyId;

use super::ExtractOpts;

/// Tables listed, and columns per table. A schema past this is a
/// generated one, and the summary stops being useful long before it.
const MAX_TABLES: usize = 64;
const MAX_COLUMNS: usize = 256;

/// Rows counted per table before the count becomes a floor. A full
/// `COUNT(*)` on a million-row table is a table scan, and this runs
/// while somebody is typing.
const ROW_COUNT_CAP: i64 = 100_000;

/// The longest value SQLite may build while an untrusted file is read.
const MAX_VALUE_BYTES: i32 = 1_000_000;

/// Open a database file someone else made: read-only, its schema unable to
/// run a function it defines (`trusted_schema = OFF`), and no value longer
/// than `MAX_VALUE_BYTES` built while it is read (Gemini's review, S-9).
fn open_untrusted(path: &Path) -> rusqlite::Result<Connection> {
    let conn = Connection::open_with_flags(
        read_only_uri(path),
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_URI,
    )?;
    conn.pragma_update(None, "trusted_schema", "OFF")?;
    conn.set_limit(
        rusqlite::limits::Limit::SQLITE_LIMIT_LENGTH,
        MAX_VALUE_BYTES,
    )?;
    Ok(conn)
}

pub(crate) fn extract(path: &Path, opts: &ExtractOpts) -> Result<PropertyMap, PropertyError> {
    let conn = open_untrusted(path)
        .map_err(|e| PropertyError::malformed("sqlite", path, e.to_string()))?;

    let mut props = PropertyMap::new();
    let mut tables: Vec<String> = Vec::new();
    {
        let mut stmt = conn
            .prepare(
                "SELECT name FROM sqlite_master \
                 WHERE type = 'table' AND name NOT LIKE 'sqlite_%' \
                 ORDER BY name LIMIT ?1",
            )
            .map_err(|e| PropertyError::malformed("sqlite", path, e.to_string()))?;
        let rows = stmt
            .query_map([MAX_TABLES as i64], |r| r.get::<_, String>(0))
            .map_err(|e| PropertyError::malformed("sqlite", path, e.to_string()))?;
        for name in rows.flatten() {
            tables.push(name);
        }
    }

    props.insert(PropertyId::TableCount, tables.len() as i64);
    if tables.is_empty() {
        return Ok(props);
    }
    props.insert_text(PropertyId::TableNames, tables.join(", "));

    let mut columns: Vec<String> = Vec::new();
    let mut total_rows = 0i64;
    for table in &tables {
        if opts.expired() {
            break;
        }
        // `pragma_table_info` is parameterised, so the table name is
        // bound rather than interpolated. The row count below cannot
        // be — SQLite has no parameter form for an identifier — so it
        // goes through `quote_identifier` instead.
        if let Ok(mut stmt) = conn.prepare("SELECT name FROM pragma_table_info(?1)") {
            if let Ok(rows) = stmt.query_map([table], |r| r.get::<_, String>(0)) {
                for column in rows.flatten() {
                    if columns.len() >= MAX_COLUMNS {
                        break;
                    }
                    if !columns.contains(&column) {
                        columns.push(column);
                    }
                }
            }
        }
        let sql = format!(
            "SELECT COUNT(*) FROM (SELECT 1 FROM {} LIMIT {ROW_COUNT_CAP})",
            quote_identifier(table)
        );
        if let Ok(n) = conn.query_row(&sql, [], |r| r.get::<_, i64>(0)) {
            total_rows = total_rows.saturating_add(n);
        }
    }
    if !columns.is_empty() {
        props.insert_text(PropertyId::ColumnNames, columns.join(", "));
    }
    props.insert(PropertyId::RowCount, total_rows);
    Ok(props)
}

/// `file:` URI for a path, read-only and immutable.
///
/// Percent-encoding matters here for correctness as much as for safety:
/// a `?` or `#` in a filename would otherwise start the query or
/// fragment part and silently open a different file — or none.
/// Cut `line` to at most `max` bytes, on a character boundary: cut at the byte
/// count, a multi-byte character there panicked (Gemini's review, B-7).
fn truncate_chars(line: &mut String, max: usize) {
    if line.len() > max {
        let mut cut = max;
        while !line.is_char_boundary(cut) {
            cut -= 1;
        }
        line.truncate(cut);
    }
}

fn read_only_uri(path: &Path) -> String {
    let raw = path.to_string_lossy().replace('\\', "/");
    let mut out = String::from("file:");
    // An absolute Windows path (`C:/x`) needs a leading slash to be a
    // valid URI path.
    if raw.chars().nth(1) == Some(':') {
        out.push('/');
    }
    for c in raw.chars() {
        match c {
            '?' | '#' | '%' => out.push_str(&format!("%{:02X}", c as u32)),
            _ => out.push(c),
        }
    }
    out.push_str("?mode=ro&immutable=1");
    out
}

/// Double-quote an identifier for interpolation, doubling any embedded
/// quote. The table names come from `sqlite_master` rather than from a
/// user, but they are still attacker-controlled — the attacker being
/// whoever wrote the `.db` that happens to be in the indexed folder.
fn quote_identifier(name: &str) -> String {
    format!("\"{}\"", name.replace('"', "\"\""))
}

/// Peek at the first rows of the text columns of one table.
///
/// SRC-N15's opt-in half, exposed for the content-lens extractor rather
/// than used here: this crate stores properties, and row text is
/// content. Returns the values as strings, capped both ways.
pub fn peek_rows(
    path: &Path,
    max_rows: usize,
    max_chars: usize,
    deadline: Option<Instant>,
) -> Result<Vec<String>, PropertyError> {
    let conn = Connection::open_with_flags(
        read_only_uri(path),
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_URI,
    )
    .map_err(|e| PropertyError::malformed("sqlite", path, e.to_string()))?;

    let mut tables: Vec<String> = Vec::new();
    {
        let mut stmt = conn
            .prepare(
                "SELECT name FROM sqlite_master \
                 WHERE type = 'table' AND name NOT LIKE 'sqlite_%' ORDER BY name LIMIT ?1",
            )
            .map_err(|e| PropertyError::malformed("sqlite", path, e.to_string()))?;
        let rows = stmt
            .query_map([MAX_TABLES as i64], |r| r.get::<_, String>(0))
            .map_err(|e| PropertyError::malformed("sqlite", path, e.to_string()))?;
        tables.extend(rows.flatten());
    }

    let mut out = Vec::new();
    for table in tables {
        if out.len() >= max_rows || deadline.is_some_and(|d| Instant::now() >= d) {
            break;
        }
        let sql = format!(
            "SELECT * FROM {} LIMIT {}",
            quote_identifier(&table),
            max_rows - out.len()
        );
        let Ok(mut stmt) = conn.prepare(&sql) else {
            continue;
        };
        let count = stmt.column_count();
        let Ok(mut rows) = stmt.query([]) else {
            continue;
        };
        while let Ok(Some(row)) = rows.next() {
            let mut line = String::new();
            for i in 0..count {
                // Only text. A blob is bytes nobody can search and a
                // number is not what "text columns" meant.
                if let Ok(v) = row.get::<_, String>(i) {
                    if !line.is_empty() {
                        line.push(' ');
                    }
                    line.push_str(&v);
                }
                if line.len() >= max_chars {
                    truncate_chars(&mut line, max_chars);
                    break;
                }
            }
            if !line.is_empty() {
                out.push(line);
            }
            if out.len() >= max_rows {
                break;
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::extract::extract as extract_path;
    use crate::value::PropertyValue;
    use tempfile::TempDir;

    /// B-7 (Gemini, 2026-12-01): a peeked row was cut at a byte count, which
    /// panics inside a multi-byte character.
    #[test]
    fn a_peeked_row_is_cut_on_a_character_boundary() {
        let mut line = "aé".repeat(10);
        truncate_chars(&mut line, 2);
        assert_eq!(line, "a");
        let mut short = "ok".to_string();
        truncate_chars(&mut short, 10);
        assert_eq!(short, "ok");
    }

    /// S-9 (Gemini, 2026-12-01): a database file someone else made is opened
    /// so its schema can run no function it defines, and no value longer
    /// than 1 MB can be built while it is read.
    #[test]
    fn an_untrusted_database_is_opened_hardened() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("x.db");
        Connection::open(&path)
            .unwrap()
            .execute_batch("CREATE TABLE t(a);")
            .unwrap();
        let conn = open_untrusted(&path).unwrap();
        let trusted: i64 = conn
            .query_row("PRAGMA trusted_schema", [], |r| r.get(0))
            .unwrap();
        assert_eq!(trusted, 0);
        assert_eq!(
            conn.limit(rusqlite::limits::Limit::SQLITE_LIMIT_LENGTH)
                .unwrap(),
            MAX_VALUE_BYTES
        );
    }

    fn make_db(path: &Path) {
        let conn = Connection::open(path).unwrap();
        conn.execute_batch(
            "CREATE TABLE notes (id INTEGER PRIMARY KEY, title TEXT, body TEXT);
             CREATE TABLE tags (id INTEGER PRIMARY KEY, label TEXT);
             INSERT INTO notes (title, body) VALUES ('first', 'hello world');
             INSERT INTO notes (title, body) VALUES ('second', 'goodbye');
             INSERT INTO tags (label) VALUES ('urgent');",
        )
        .unwrap();
    }

    #[test]
    fn reads_tables_columns_and_a_row_count() {
        let dir = TempDir::new().unwrap();
        let p = dir.path().join("notes.sqlite");
        make_db(&p);
        let props = extract_path(&p).unwrap();
        assert_eq!(
            props.get(PropertyId::TableCount),
            Some(&PropertyValue::Int(2))
        );
        assert_eq!(
            props.get(PropertyId::TableNames),
            Some(&PropertyValue::Text("notes, tags".into()))
        );
        let columns = props
            .get(PropertyId::ColumnNames)
            .and_then(PropertyValue::as_str)
            .unwrap();
        assert!(columns.contains("title"), "{columns}");
        assert!(columns.contains("label"), "{columns}");
        assert_eq!(
            props.get(PropertyId::RowCount),
            Some(&PropertyValue::Int(3))
        );
    }

    #[test]
    fn row_contents_are_not_stored_as_properties() {
        // The whole point of the opt-in: schema is metadata, rows are
        // somebody's data.
        let dir = TempDir::new().unwrap();
        let p = dir.path().join("private.db");
        make_db(&p);
        let props = extract_path(&p).unwrap();
        for (_, v) in props.iter() {
            if let Some(s) = v.as_str() {
                assert!(!s.contains("hello world"), "row text leaked into {s}");
            }
        }
    }

    #[test]
    fn peek_rows_returns_text_when_asked() {
        let dir = TempDir::new().unwrap();
        let p = dir.path().join("notes.db");
        make_db(&p);
        let rows = peek_rows(&p, 10, 200, None).unwrap();
        assert!(
            rows.iter().any(|r| r.contains("hello world")),
            "got {rows:?}"
        );
    }

    #[test]
    fn a_file_that_is_not_a_database_is_not_an_error() {
        let dir = TempDir::new().unwrap();
        let p = dir.path().join("fake.db");
        std::fs::write(&p, b"just text").unwrap();
        assert!(extract_path(&p).unwrap().is_empty());
    }

    #[test]
    fn identifiers_with_quotes_are_escaped() {
        assert_eq!(quote_identifier(r#"we"ird"#), r#""we""ird""#);
    }

    #[test]
    fn uris_escape_the_characters_that_would_change_the_target() {
        let uri = read_only_uri(Path::new("/tmp/od#d?.db"));
        assert!(uri.starts_with("file:/tmp/od%23d%3F.db?"), "{uri}");
        assert!(uri.ends_with("mode=ro&immutable=1"));
        // A Windows path gains the leading slash a URI needs.
        let win = read_only_uri(Path::new(r"C:\data\x.db"));
        assert!(win.starts_with("file:/C:/data/x.db?"), "{win}");
    }

    #[test]
    fn a_table_named_to_look_like_sql_does_not_execute() {
        let dir = TempDir::new().unwrap();
        let p = dir.path().join("hostile.db");
        {
            let conn = Connection::open(&p).unwrap();
            conn.execute_batch(
                r#"CREATE TABLE "a"" ; DROP TABLE x; --" (v TEXT);
                   INSERT INTO "a"" ; DROP TABLE x; --" VALUES ('kept');"#,
            )
            .unwrap();
        }
        let props = extract_path(&p).unwrap();
        assert_eq!(
            props.get(PropertyId::TableCount),
            Some(&PropertyValue::Int(1))
        );
        assert_eq!(
            props.get(PropertyId::RowCount),
            Some(&PropertyValue::Int(1))
        );
    }
}
