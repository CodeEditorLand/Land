//! # Identity::Snapshot::Status: package-relative status path
//!
//! ## Contract
//!
//! - `Fn(<Prefix>, <At>) -> Option<PathBuf>`: the package-relative path of one
//!   status entry, or none when it is outside the prefix or equals it.
//!
//! ## Limits
//!
//! - Private to `Snapshot`; strips the prefix only.

/// The package-relative path of one status entry, or none when it is outside
/// the prefix or equals it.
pub(super) fn Fn(Prefix: &Path, At: &str) -> Option<PathBuf> {
	let Relative = Path::new(At).strip_prefix(Prefix).ok()?.to_path_buf();

	match Relative.as_os_str().is_empty() {
		true => None,

		false => Some(Relative),
	}
}

use std::path::{Path, PathBuf};
