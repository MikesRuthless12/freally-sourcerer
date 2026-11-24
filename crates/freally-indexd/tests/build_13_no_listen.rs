//! Re-export of the Build 13 "nothing listens" smoke so it runs under `cargo test --workspace`.
//!
//! `tests/smoke/build_13_no_listen.rs` is the canonical source.

#[path = "../../../tests/smoke/build_13_no_listen.rs"]
mod build_13_no_listen;
