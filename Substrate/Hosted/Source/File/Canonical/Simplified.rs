//! # Hosted::File::Reads::Canonical::Simplified: drop a safe Windows verbatim prefix
//!
//! ## Contract
//!
//! - `Fn(<PathBuf>) -> PathBuf`: removes a Windows verbatim disk prefix when
//!   the regular form is safe; elsewhere returns the path unchanged.
//!
//! ## Limits
//!
//! - Simplification never changes which file is named.

/// Removes a Windows verbatim disk prefix when the regular form is safe.
pub(super) fn Fn(At: PathBuf) -> PathBuf {
	#[cfg(not(windows))]
	{
		At
	}

	#[cfg(windows)]
	{
		match super::Strip::Fn(&At) {
			Some(Text) => PathBuf::from(Text),

			None => At,
		}
	}
}

use std::path::PathBuf;
