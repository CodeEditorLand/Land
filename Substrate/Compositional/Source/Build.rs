//! # Compositional::Build: the build-script shim as data
//!
//! ## Contract
//!
//! - `Build::Struct` MUST hold `rerun-if-changed` paths,
//!   `rerun-if-env-changed` names, `rustc-env` pairs, `rustc-cfg` flags,
//!   `rustc-check-cfg` names and `cargo:warning` messages; `Build::Lines` MUST
//!   be the only renderer of Cargo directives; `Build::Emit` MUST validate and
//!   print.
//! - A direct `println!` in a build script MUST be refused.
//!
//! ## Limits
//!
//! - Pure half of the build backplane; a build script becomes a declaration.
//! - No hand-printed Cargo directives.
//! - A hidden input: every watched path, env and cfg is in the record.
//! - A filesystem or environment read: the caller supplies the values.

pub mod Build;

pub mod Render;
