//! # Compositional::Environment: one reader for `.env.Land*`
//!
//! ## Contract
//!
//! - The reader MUST discover the Land root, merge `.env.Land*` in documented
//!   order, parse key/value lines, pre-warm keys into `cargo:rustc-env` and
//!   render the generated `Environment.rs` module.
//! - A hardcoded key list MUST be refused; keys come from files and caller; a
//!   missing root MUST fall back to caller environment with no watches.
//!
//! ## Limits
//!
//! - One reader keeps the env-file order and shell unquoting rules for every
//!   Element.
//! - No per-build-script copy of the discovery order.

pub mod Root;

pub mod Resolve;

pub mod Parse;

pub mod Prewarm;

pub mod Emit;

pub mod Manifest;
