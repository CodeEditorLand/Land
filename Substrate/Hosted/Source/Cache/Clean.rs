//! # Hosted::Cache::Clean: lexical path component cleanup
//!
//! ## Contract
//!
//! - `Fn(At) -> PathBuf`: removes `.` components and resolves `..` by popping
//!   the previous output component without touching the filesystem.
//!
//! ## Limits
//!
//! - Lexical only; does not canonicalize symlinks or check existence.

use std::path::{Component, Path, PathBuf};

/// Lexically remove `.` and `..` components without touching the filesystem.
pub fn Fn(At: &Path) -> PathBuf {
	let mut Out = PathBuf::new();

	for Component in At.components() {
		match Component {
			Component::CurDir => {},

			Component::ParentDir => {
				let _ = Out.pop();
			},

			Other => Out.push(Other.as_os_str()),
		}
	}

	Out
}
