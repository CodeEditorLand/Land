//! # Hosted::Walk::Files: recursive files, optionally one extension
//!
//! ## Contract
//!
//! - `Fn(<Dir>, <Extension>) -> Vec<PathBuf>`: recursive files, optionally
//!   keeping one extension.
//! - `MUST` return the listing sorted (mechanism: `FilesAny::Fn`).
//!
//! ## Limits
//!
//! - Skips unreadable entries and yields no error; only
//!   `FilesAnyResult::Fn` reports walk errors.
//! - An extension is compared without the leading dot.

use std::path::{
	Path,
	PathBuf,
};

/// Recursively lists files under `Dir`, optionally keeping one extension.
pub fn Fn(Dir:&Path, Extension:Option<&str>) -> Vec<PathBuf> {
	match Extension {
		Some(Ext) => super::FilesAny::Fn(Dir, &[Ext]),

		None => super::FilesAny::Fn(Dir, &[]),
	}
}
