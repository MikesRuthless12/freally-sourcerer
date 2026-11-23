//! Re-export of the OS-agnostic Build 8 tags, notes and collections smoke
//! so it runs under `cargo test --workspace`.
//!
//! `tests/smoke/build_08_tags.rs` is the canonical source.

#[path = "../../../tests/smoke/build_08_tags.rs"]
mod build_08_tags;
