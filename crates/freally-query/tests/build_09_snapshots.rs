//! Re-export of the OS-agnostic Build 9 snapshot smoke so it runs under
//! `cargo test --workspace`.
//!
//! `tests/smoke/build_09_snapshots.rs` is the canonical source.

#[path = "../../../tests/smoke/build_09_snapshots.rs"]
mod build_09_snapshots;
