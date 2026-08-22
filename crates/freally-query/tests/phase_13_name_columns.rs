//! Shim so the Phase-13 name-column smoke test runs under `cargo test
//! --workspace`. Canonical source: `tests/smoke/phase_13_name_columns.rs`.

#[path = "../../../tests/smoke/phase_13_name_columns.rs"]
mod phase_13_name_columns;
