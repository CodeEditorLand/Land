//! # Factory::Build: the build-script entry point
//!
//! ## Contract
//!
//! - One call MUST expand a crate's authored source directory into
//!   `$OUT_DIR/Factory/`, report the authored directory and provider watch
//!   paths to Cargo, and return a summary of changes.
//! - An expansion failure MUST return the authored path; a provider error MUST
//!   return the key name; a missing authored directory MUST yield an empty
//!   summary, not an error.
//!
//! ## Limits
//!
//! - Cargo runs build scripts before compilation; ordinary Rust lands in
//!   `OUT_DIR/Factory/`.
//! - No separate `Expand` command.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Expand;

pub mod WithProvider;
