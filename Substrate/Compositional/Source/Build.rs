//! # Compositional::Build: the build-script shim as data
//!
//! ## Contract
//!
//! - `Build::BuildBuild` MUST hold `rerun-if-changed` paths,
//!   `rerun-if-env-changed` names, `rustc-env` pairs, `rustc-cfg` flags,
//!   `rustc-check-cfg` names and `cargo:warning` messages; `Build::Lines` MUST
//!   be the only renderer of Cargo directives; `Build::Emit` MUST validate and
//!   print.
//! - A direct `println!` in a build script MUST be refused.
//! - `Watch_Existing` MUST record a path only when it exists on disk: Cargo
//!   treats a watched missing path as stale on every build, so optional or
//!   generated inputs are watched only once present.
//! - Build-script invalidation contract: watch only real semantic inputs -
//!   authored source/configuration files and their existing directories, the
//!   dependency lockfile and the repository revision references - and never
//!   volatile VCS state (`.git/index`), absent paths, or generated/cache trees
//!   the build itself writes (rustdoc trees, fact staging, package-manager
//!   directories, platform payload directories).
//!
//! ## Limits
//!
//! - Pure half of the build backplane; a build script becomes a declaration.
//! - No hand-printed Cargo directives.
//! - A hidden input: every watched path, env and cfg is in the record.
//! - A filesystem or environment read: the caller supplies the values.

pub mod Build;

pub mod Render;
