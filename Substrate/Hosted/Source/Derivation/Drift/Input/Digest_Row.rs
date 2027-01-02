//! # Hosted::Derivation::Drift::Input::Digest_Row: recompute one declared digest row below the root

/// Recompute one declared digest row below `Root` through `Hosted::Digest`.
/// Returns `Ok(None)` when the row's path is missing, `Ok(Some((SHA, Bytes)))`
/// when it is present, and `Err(message)` when it is unreadable.
///
/// # Errors
///
/// Returns a message naming the unreadable path.
pub fn Fn(
	Root: &Path,

	Row: &DigestRow,
) -> Result<Option<(String, u64)>, String> {
	match Row.Kind.as_str() {
		"Symbolic" => Ok(None),

		"Missing" => Ok(None),

		"File" | "Section" => {
			let At = Root.join(crate::Certificate::Row_State::Row_Path(Row));

			if !At.exists() {
				return Ok(None);
			}

			crate::Digest::Tree::File(&At).map(Some)
		},

		"Directory" => {
			let At = Root.join(&Row.Path);

			if !At.is_dir() {
				return Ok(None);
			}

			crate::Digest::Tree::Directory(&At).map(Some)
		},

		"Glob" => {
			match crate::Digest::Tree::Glob(Root, &Row.Path)? {
				(SHA, Bytes) if SHA.is_empty() => Ok(None),

				Value => Ok(Some(Value)),
			}
		},

		_ => Ok(None),
	}
}

use std::path::Path;

use crate::Certificate::DigestRow;
