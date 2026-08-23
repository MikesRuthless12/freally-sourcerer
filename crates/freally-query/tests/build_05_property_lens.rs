//! Re-export of the OS-agnostic Build 5 property-lens smoke so it runs
//! under `cargo test --workspace`. Canonical source:
//! `tests/smoke/build_05_property_lens.rs`.

#[path = "../../../tests/smoke/build_05_property_lens.rs"]
mod build_05_property_lens;
