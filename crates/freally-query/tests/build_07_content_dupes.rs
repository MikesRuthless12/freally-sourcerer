//! Re-export of the OS-agnostic Build 7 DSL smoke so it runs under
//! `cargo test --workspace`.
//!
//! `tests/smoke/build_07_content_dupes.rs` is the canonical source.

#[path = "../../../tests/smoke/build_07_content_dupes.rs"]
mod build_07_content_dupes;
