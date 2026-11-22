//! Re-export of the OS-agnostic Build 7 similarity smoke so it runs under
//! `cargo test --workspace`.
//!
//! `tests/smoke/build_07_similar.rs` is the canonical source.

#[path = "../../../tests/smoke/build_07_similar.rs"]
mod build_07_similar;
