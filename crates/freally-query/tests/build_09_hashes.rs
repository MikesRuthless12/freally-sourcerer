//! Re-export of the OS-agnostic Build 9 file-hash smoke so it runs under
//! `cargo test --workspace`.
//!
//! `tests/smoke/build_09_hashes.rs` is the canonical source.

#[path = "../../../tests/smoke/build_09_hashes.rs"]
mod build_09_hashes;
