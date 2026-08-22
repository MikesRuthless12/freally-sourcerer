//! Shim so the Phase-13 path-prefix smoke test runs under `cargo test
//! --workspace`. Canonical source: `tests/smoke/phase_13_path_prefix.rs`.

#[path = "../../../tests/smoke/phase_13_path_prefix.rs"]
mod phase_13_path_prefix;
