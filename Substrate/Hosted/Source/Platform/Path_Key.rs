//! # Hosted::Platform::Path_Key: canonical comparison key for local paths
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> String`: returns one comparison key for a local filesystem
//!   path. An existing path is resolved through `File::Reads::Canonical::Resolve`, so
//!   junctions, symlinks, Windows 8.3 short names and drive-letter casing
//!   collapse to the physical path; a missing path resolves its longest
//!   existing ancestor and appends the remaining components.
//! - `MUST` produce `/`-separated text on Windows, strip a Windows verbatim
//!   `\\?\` / `\\?\UNC\` prefix, collapse `.` and `..` lexically, and fold case
//!   through `Spatial::Path::Fold_Case` (Unicode lower case on Windows/macOS,
//!   unchanged on Linux).
//! - `Same(<Left>, <Right>) -> bool`: compares the two keys.
//!
//! ## Limits
//!
//! - The key is for comparison and identity only; never pass it back to the
//!   filesystem (Windows folding loses the original spelling).
//! - A relative path resolves against the process current directory at call
//!   time; a missing path whose existing ancestor cannot be canonicalised falls
//!   back to the lexically absolute spelling.

/// Returns the canonical comparison key for `At`.
pub fn Fn(At: &Path) -> String {
	let Resolved = Resolve_Nearest(At);

	let Text = Resolved.to_string_lossy();

	let Plain = Plain_Text(&Text);

	Spatial::Path::Fold_Case::Fn(&Plain).into_owned()
}

/// Whether `Left` and `Right` name the same local path under the target's
/// comparison policy.
pub fn Same(Left: &Path, Right: &Path) -> bool { Fn(Left) == Fn(Right) }

/// Resolves `At`, or its longest existing ancestor with the tail appended.
fn Resolve_Nearest(At: &Path) -> PathBuf {
	let Absolute = Absolute_Path(At);

	let mut Existing = Absolute.as_path();

	let mut Tail: Vec<OsString> = Vec::new();

	loop {
		if let Ok(Real) = crate::File::Reads::Canonical::Resolve(Existing) {
			let mut Out = Real;

			for Name in Tail.iter().rev() {
				Out.push(Name);
			}

			return Out;
		}

		match Existing.parent() {
			Some(Parent) if !Parent.as_os_str().is_empty() => {
				if let Some(Name) = Existing.file_name() {
					Tail.push(Name.to_os_string());
				}

				Existing = Parent;
			},

			_ => return Absolute,
		}
	}
}

/// Makes `At` absolute and collapses `.` and `..` without touching the disk.
fn Absolute_Path(At: &Path) -> PathBuf {
	let Base = if At.is_absolute() {
		At.to_path_buf()
	} else {
		match std::env::current_dir() {
			Ok(Current) => Current.join(At),

			Err(_) => At.to_path_buf(),
		}
	};

	let mut Out = PathBuf::new();

	for Each in Base.components() {
		match Each {
			Component::Prefix(Prefix) => Out.push(Prefix.as_os_str()),

			Component::RootDir => Out.push(Each.as_os_str()),

			Component::CurDir => {},

			Component::ParentDir => {
				Out.pop();
			},

			Component::Normal(Name) => Out.push(Name),
		}
	}

	Out
}

/// `/`-separated text without a Windows verbatim prefix.
fn Plain_Text(Text: &str) -> String {
	#[cfg(windows)]
	{
		let Slashed = Text.replace('\\', "/");

		if let Some(Rest) = Slashed.strip_prefix("//?/UNC/") {
			return format!("//{Rest}");
		}

		if let Some(Rest) = Slashed.strip_prefix("//?/") {
			return Rest.to_string();
		}

		return Slashed;
	}

	#[cfg(not(windows))]
	{
		Text.to_string()
	}
}

use std::{
	ffi::OsString,
	path::{Component, Path, PathBuf},
};
