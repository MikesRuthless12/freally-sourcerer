//! Shim so the Phase-13 narrowing smoke test runs under `cargo test
//! --workspace`. Canonical source: `tests/smoke/phase_13_narrowing.rs`.

#[path = "../../../tests/smoke/phase_13_narrowing.rs"]
mod phase_13_narrowing;
