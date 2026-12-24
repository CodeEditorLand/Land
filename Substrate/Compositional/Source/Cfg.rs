//! # Compositional::Cfg: cfg names as a pure set
//!
//! ## Contract
//!
//! - A cfg set MUST answer name matching and `cargo:rustc-check-cfg`
//!   declaration; `Flag` MUST ignore an empty name; the set MUST deduplicate.
//! - A runtime read MUST be refused; the caller supplies names and values.
//!
//! ## Limits
//!
//! - Pure set only; no file or process I/O.
//! - A hand-spelled flag has no owner and no closure.

pub mod Capability;

pub mod Cfg;
