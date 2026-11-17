use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

use anyhow::{Context, Result, bail};

use crate::workspace_root;

const SOURCE_LOCALE: &str = "en";
const FILENAME: &str = "freally.ftl";

pub fn run(locales: Option<PathBuf>) -> Result<()> {
    let root = locales.unwrap_or_else(|| workspace_root().join("locales"));

    let source_path = root.join(SOURCE_LOCALE).join(FILENAME);
    let source = fs::read_to_string(&source_path)
        .with_context(|| format!("read source locale {}", source_path.display()))?;
    let source_keys = extract_keys(&source);

    if source_keys.is_empty() {
        bail!("source locale {} has no keys", source_path.display());
    }

    let mut errors: Vec<String> = Vec::new();
    let mut checked = 0usize;

    // Every property has a name (Build 5, TASK-017); the other locales are
    // held to English's keys below, so English naming each is enough.
    let registry_path = workspace_root()
        .join("crates")
        .join("freally-properties")
        .join("src")
        .join("registry.rs");
    let registry = fs::read_to_string(&registry_path)
        .with_context(|| format!("read the property registry {}", registry_path.display()))?;
    if registry_keys(&registry).is_empty() {
        bail!("no property found in {}", registry_path.display());
    }
    for id in missing_property_names(&registry, &source_keys) {
        errors.push(format!("[{SOURCE_LOCALE}] a property has no name: {id}"));
    }

    let entries =
        fs::read_dir(&root).with_context(|| format!("read locales dir {}", root.display()))?;
    for entry in entries {
        let entry = entry?;
        if !entry.file_type()?.is_dir() {
            continue;
        }
        let locale = entry.file_name().to_string_lossy().to_string();
        if locale == SOURCE_LOCALE {
            continue;
        }
        let path = entry.path().join(FILENAME);
        if !path.exists() {
            errors.push(format!("missing {}", path.display()));
            continue;
        }
        let body = fs::read_to_string(&path)?;
        let keys = extract_keys(&body);
        let missing: Vec<_> = source_keys.difference(&keys).cloned().collect();
        let extra: Vec<_> = keys.difference(&source_keys).cloned().collect();
        if !missing.is_empty() {
            errors.push(format!("[{}] missing keys: {}", locale, missing.join(", ")));
        }
        if !extra.is_empty() {
            errors.push(format!("[{}] unknown keys: {}", locale, extra.join(", ")));
        }
        checked += 1;
    }

    if errors.is_empty() {
        println!(
            "i18n-lint OK: {} key(s) across {} non-source locale(s) (source: {})",
            source_keys.len(),
            checked,
            SOURCE_LOCALE
        );
        Ok(())
    } else {
        for e in &errors {
            eprintln!("{e}");
        }
        bail!("i18n-lint failed: {} issue(s)", errors.len());
    }
}

/// Extract Fluent message identifiers (lines starting with `<id> = ...`).
fn extract_keys(body: &str) -> BTreeSet<String> {
    let mut keys = BTreeSet::new();
    for raw in body.lines() {
        let line = raw.trim_end();
        if line.is_empty()
            || line.starts_with('#')
            || line.starts_with(' ')
            || line.starts_with('\t')
        {
            continue;
        }
        if let Some(eq) = line.find('=') {
            let id = line[..eq].trim();
            if is_valid_ident(id) {
                keys.insert(id.to_string());
            }
        }
    }
    keys
}

/// Every property in the registry (`crates/freally-properties/src/
/// registry.rs`), read from its rows: `Width => "width", Int, Image;`.
fn registry_keys(registry: &str) -> Vec<String> {
    registry
        .lines()
        .map(str::trim)
        .filter(|l| !l.starts_with("//") && l.ends_with(';'))
        .filter_map(|l| {
            let (_, rest) = l.split_once("=>")?;
            let rest = rest.trim_start().strip_prefix('"')?;
            let (key, _) = rest.split_once('"')?;
            Some(key.to_string())
        })
        .collect()
}

/// The `property-<key>` messages the source locale lacks.
fn missing_property_names(registry: &str, source_keys: &BTreeSet<String>) -> Vec<String> {
    registry_keys(registry)
        .into_iter()
        .map(|k| format!("property-{k}"))
        .filter(|id| !source_keys.contains(id))
        .collect()
}

fn is_valid_ident(s: &str) -> bool {
    let mut chars = s.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if !(first.is_ascii_alphabetic() || first == '-' || first == '_') {
        return false;
    }
    chars.all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_property_with_no_name_is_named() {
        // Build 5, TASK-017: the registry is the list, read from its own
        // source (two readers must agree), and English holds the names
        // every other locale must match.
        let registry = r#"
            Width            => "width",             Int,   Image;
            // A comment => "not-a-property",
            Duration         => "duration",          Float, Video, shadowed;
        "#;
        let en: BTreeSet<String> = ["property-width".to_string()].into();
        assert_eq!(registry_keys(registry), vec!["width", "duration"]);
        assert_eq!(
            missing_property_names(registry, &en),
            vec!["property-duration"]
        );
    }
}
