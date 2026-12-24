//! # Tabular::Storage::Address: where an artefact lives, said once
//!
//! ## Contract
//!
//! - `Root::Fn(<Store>) -> Result<PathBuf, String>` MUST return the nearest
//!   ancestor holding `Element` and `Substrate`.
//! - `Resolve::Fn(<Store>, <At>) -> Result<(PathBuf, String), String>` MUST refuse
//!   an empty address, the root itself, or any path outside the root.
//! - The returned text MUST be repo-relative with `/` separators.
//!
//! ## Limits
//!
//! - A store outside the workspace falls back to the store's own directory for
//!   scratch tests.
//! - No I/O beyond ancestor directory checks.

pub mod Absolute;

pub mod Locate;

pub mod Resolve;

pub mod Root;
