//! # Hosted::File::Canonical: canonicalise with fallback
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> PathBuf`: canonicalises, falling back to `<Path>` itself
//!   when it cannot.
//! - `MUST` hide a canonicalisation failure behind the original path
//!   (mechanism: `unwrap_or_else`).
//!
//! ## Limits
//!
//! - The fallback path is not resolved; callers cannot tell whether
//!   canonicalisation succeeded.

use std::path::{
	Path,
	PathBuf,
};

/// Canonicalises `Path`, falling back to the path itself when it cannot.
pub fn Fn(Path:&Path) -> PathBuf {
	std::fs::canonicalize(Path).unwrap_or_else(|_| Path.to_path_buf())
}
