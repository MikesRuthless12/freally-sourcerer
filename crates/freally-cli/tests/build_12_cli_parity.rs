//! Re-export of the Build 12 command-line and app parity smoke, so it runs under
//! `cargo test --workspace` beside the `freally` binary it runs.
//!
//! `tests/smoke/build_12_cli_parity.rs` is the canonical source.

#[path = "../../../tests/smoke/build_12_cli_parity.rs"]
mod build_12_cli_parity;
