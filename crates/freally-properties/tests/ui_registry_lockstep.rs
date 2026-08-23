//! SRC-N01 — the Rust registry and the UI's copy of it, held together.
//!
//! `apps/freally-ui/src/lib/properties.ts` restates this crate's
//! registry so the renderer can label a column without a startup round
//! trip. Two copies of one table is a thing that drifts, and the way it
//! drifts is silent: a property added here and not there renders as a
//! column that is always blank, and one added there and not here is a
//! column the daemon will never fill.
//!
//! So the file is read and parsed. It is a fixed-shape literal — one
//! `{ key: "...", kind: "...", group: "..." }` per line — which is what
//! makes a regex-free scan honest here rather than clever.

use std::path::PathBuf;

use freally_properties::{PROPERTIES, ValueKind};

fn ui_registry_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../apps/freally-ui/src/lib/properties.ts")
}

/// `(key, kind, group)` for every entry in the TypeScript table.
fn parse_ui_registry(body: &str) -> Vec<(String, String, String)> {
    let mut out = Vec::new();
    for line in body.lines() {
        let line = line.trim();
        if !line.starts_with("{ key: \"") {
            continue;
        }
        let field = |name: &str| -> Option<String> {
            let at = line.find(&format!("{name}: \""))? + name.len() + 3;
            let rest = &line[at..];
            let end = rest.find('"')?;
            Some(rest[..end].to_string())
        };
        let (Some(key), Some(kind), Some(group)) = (field("key"), field("kind"), field("group"))
        else {
            continue;
        };
        out.push((key, kind, group));
    }
    out
}

#[test]
fn the_ui_registry_lists_exactly_the_same_properties() {
    let body = std::fs::read_to_string(ui_registry_path())
        .expect("apps/freally-ui/src/lib/properties.ts should be readable from the workspace");
    let ui = parse_ui_registry(&body);
    assert!(
        !ui.is_empty(),
        "parsed no entries out of properties.ts — the file's shape changed, \
         and this test is now asserting nothing"
    );

    let mut rust_keys: Vec<&str> = PROPERTIES.iter().map(|s| s.key).collect();
    let mut ui_keys: Vec<&str> = ui.iter().map(|(k, _, _)| k.as_str()).collect();
    rust_keys.sort_unstable();
    ui_keys.sort_unstable();
    assert_eq!(
        rust_keys, ui_keys,
        "freally_properties::PROPERTIES and properties.ts have drifted"
    );
}

#[test]
fn every_property_agrees_on_its_kind_and_group() {
    let body = std::fs::read_to_string(ui_registry_path()).expect("read properties.ts");
    for (key, kind, group) in parse_ui_registry(&body) {
        let spec = freally_properties::by_key(&key)
            .unwrap_or_else(|| panic!("properties.ts lists `{key}`, which Rust does not have"));
        let rust_kind = match spec.kind {
            ValueKind::Int => "int",
            ValueKind::Float => "float",
            ValueKind::Text => "text",
            ValueKind::Bool => "bool",
            ValueKind::Date => "date",
        };
        assert_eq!(
            rust_kind, kind,
            "`{key}` is {rust_kind} in Rust and {kind} in the UI — the column \
             would format it wrongly"
        );
        assert_eq!(
            spec.group.as_str(),
            group,
            "`{key}` is in a different group on each side, so a settings \
             toggle would switch off the wrong rows"
        );
    }
}

#[test]
fn the_shadowed_flag_agrees() {
    // The UI hides shadowed keys from the modifier hints it offers; if
    // the two disagree it would suggest `duration:` and mean something
    // else by it.
    let body = std::fs::read_to_string(ui_registry_path()).expect("read properties.ts");
    for line in body.lines() {
        let line = line.trim();
        if !line.starts_with("{ key: \"") {
            continue;
        }
        let key = line
            .split('"')
            .nth(1)
            .expect("a key literal on every entry line");
        let ui_shadowed = line.contains("shadowed: true");
        let rust_shadowed = freally_properties::by_key(key)
            .map(|s| s.shadowed)
            .unwrap_or(false);
        assert_eq!(
            rust_shadowed, ui_shadowed,
            "`{key}` disagrees about being shadowed"
        );
    }
}
