//! # Hosted::Walk::FilesAny: recursive files with no skipped directories
//!
//! ## Contract
//!
//! - `Fn(<Dir>, <Extensions>) -> Vec<PathBuf>`: `FilesAnySkipping::Fn` with no
//!   skipped names.
//! - `MUST` return the listing sorted (mechanism: `FilesAnySkipping::Fn`).
//!
//! ## Limits
//!
//! - Skips unreadable entries and yields no error.
//! - An extension is compared without the leading dot.

use std::path::{
	Path,
	PathBuf,
};

/// Recursively lists files under `Dir`, keeping any of `Extensions`; an empty
/// list keeps every file.
pub fn Fn(Dir:&Path, Extensions:&[&str]) -> Vec<PathBuf> {
	super::FilesAnySkipping::Fn(Dir, Extensions, &[])
}
