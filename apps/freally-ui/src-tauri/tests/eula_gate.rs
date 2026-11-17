//! The first-run EULA gate's persistence (the owner, 2026-11-17: every
//! app's EULA form is File Manager's, from the eula-kit), the parts that
//! need no window: what is accepted, that it survives a relaunch, and that a
//! new version asks again. The form itself is the app leg's (`eula.spec.ts`)
//! and the unit test's (`eula_gate.test.ts`).
//!
//! Acceptance lives in its own file (`eula.json` beside `settings.json`), so
//! no settings save, reset or profile load can clear it.

use freally_ui_lib::eula::{EULA_TEXT, EULA_VERSION, accepted_version_in, record_acceptance};
use tempfile::tempdir;

/// A fresh install has accepted nothing: the gate shows.
#[test]
fn a_fresh_install_has_accepted_nothing() {
    let dir = tempdir().unwrap();
    assert_eq!(accepted_version_in(&dir.path().join("eula.json")), None);
}

/// Agree, then relaunch: the same version is accepted and never asked again.
#[test]
fn acceptance_survives_a_relaunch() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("eula.json");
    record_acceptance(&path).unwrap();
    assert_eq!(accepted_version_in(&path).as_deref(), Some(EULA_VERSION));
}

/// A new agreement asks again: an older version on record is not this one.
#[test]
fn a_new_version_asks_again() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("eula.json");
    std::fs::write(&path, r#"{ "accepted_version": "2000-01-01" }"#).unwrap();
    assert_ne!(accepted_version_in(&path).as_deref(), Some(EULA_VERSION));
}

/// A damaged record is no acceptance: the gate shows, it never lets through.
#[test]
fn a_damaged_record_is_no_acceptance() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("eula.json");
    std::fs::write(&path, b"{ not json").unwrap();
    assert_eq!(accepted_version_in(&path), None);
}

/// The text the user accepts is the repository's `EULA.md`, versioned by date.
#[test]
fn the_agreement_is_embedded_and_versioned() {
    assert!(EULA_TEXT.contains("End User License Agreement"));
    assert!(EULA_TEXT.contains("Freally Sourcerer"));
    // A material clause the acceptance binds the user to.
    assert!(EULA_TEXT.contains("solely"));
    assert_eq!(EULA_VERSION.split('-').count(), 3, "date-stamped version");
}

/// The kit draws headings, bold, italic, code, quotes, lists and rules;
/// links, tables and code fences would read as literal text. Emphasis
/// markers stay balanced so no stray asterisk shows.
#[test]
fn the_agreement_stays_within_what_the_form_draws() {
    for line in EULA_TEXT.lines() {
        let t = line.trim_start();
        assert!(!t.contains("]("), "links are not drawn: {line:?}");
        assert!(!t.starts_with("```"), "code fences are not drawn: {line:?}");
        assert!(!t.contains('|'), "tables are not drawn: {line:?}");
    }
    assert_eq!(EULA_TEXT.matches("**").count() % 2, 0, "unbalanced **");
    assert_eq!(
        EULA_TEXT.replace("**", "").matches('*').count() % 2,
        0,
        "unbalanced *"
    );
}
