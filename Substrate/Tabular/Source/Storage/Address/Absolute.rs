//! # Tabular::Storage::Address::Absolute: Absolute

/// Make a path absolute and lexically normal, without touching the filesystem.
///
/// Lexical rather than `canonicalize`: the store and the artefact must be
/// resolved by the same rule even when the artefact does not exist yet (the
/// refusal for an absent address belongs to `Digest`), and a symlink resolved
/// on one side only would give one tree two names.
pub(in crate::Storage::Address) fn Fn(One:&Path) -> Result<PathBuf, String> {

	let Joined = if One.is_absolute() {
		One.to_path_buf()
	} else {
		std::env::current_dir()
			.map_err(|Each| {
				format!(
					"cannot resolve `{}` against the working directory: {Each}",

					One.display()
				)
			})?
			.join(One)
	};

	let mut Out = PathBuf::new();

	for Each in Joined.components() {
		match Each {
			Component::CurDir => {},

			Component::ParentDir => {
				Out.pop();
			},

			Other => Out.push(Other.as_os_str()),
		}
	}

	Ok(Out)
}

use std::path::{Component, Path, PathBuf};
