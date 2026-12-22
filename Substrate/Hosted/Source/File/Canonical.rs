//! # Hosted::File::Canonical: canonicalise with fallback
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> PathBuf`: canonicalises, falling back to `<Path>` itself
//!   when it cannot.
//! - `MUST` hide a canonicalisation failure behind the original path
//!   (mechanism: `match` in `Fn`).
//! - `MUST` return a Windows canonical path without the `\\?\` verbatim disk
//!   prefix when the regular form is safe (mechanism: `Simplified`), so
//!   canonical paths can be serialized and passed to child processes.
//!
//! ## Limits
//!
//! - The fallback path is not resolved; callers cannot tell whether
//!   canonicalisation succeeded.
//! - A UNC verbatim path, a reserved file name, a trailing dot or space, a path
//!   over the legacy length limit or a non-Unicode path keeps its verbatim
//!   prefix; simplification never changes which file is named.

use std::path::{Path, PathBuf};

/// Canonicalises `Path`, falling back to the path itself when it cannot.
pub fn Fn(Path:&Path) -> PathBuf {
	match std::fs::canonicalize(Path) {
		Ok(At) => Simplified(At),

		Err(_) => Path.to_path_buf(),
	}
}

/// Removes a Windows verbatim disk prefix when the regular form is safe.
fn Simplified(At:PathBuf) -> PathBuf {
	#[cfg(not(windows))]
	{
		At
	}

	#[cfg(windows)]
	{
		match Strip(&At) {
			Some(Text) => PathBuf::from(Text),

			None => At,
		}
	}
}

/// The path without its `\\?\` prefix, when the remainder names the same file
/// in the regular Windows form.
#[cfg(windows)]
fn Strip(At:&Path) -> Option<String> {
	use std::path::{Component, Prefix};

	let mut Parts = At.components();

	match Parts.next() {
		Some(Component::Prefix(Kind))
			if matches!(Kind.kind(), Prefix::VerbatimDisk(..)) => {},

		_ => return None,
	}

	for Each in Parts {
		match Each {
			Component::RootDir => {},

			Component::Normal(Name) => {
				if !Valid(Name) || Reserved(Name) {
					return None;
				}
			},

			_ => return None,
		}
	}

	if At.as_os_str().len() > 260 && Wide(At.as_os_str()) > 260 {
		return None;
	}

	At.to_str()?.get(4..).map(|Each| Each.to_string())
}

/// Whether one path component keeps its meaning outside the verbatim form.
#[cfg(windows)]
fn Valid(Name:&std::ffi::OsStr) -> bool {
	if Name.len() > 255 && Wide(Name) > 255 {
		return false;
	}

	let Some(Text) = Name.to_str() else {
		return false;
	};

	let Bytes = Text.as_bytes();

	if Bytes.is_empty() {
		return false;
	}

	if Bytes.iter().any(|Each| {
		matches!(
			*Each,
			0..=31
				| b'<'
				| b'>'
				| b':'
				| b'"'
				| b'/'
				| b'\\'
				| b'|'
				| b'?'
				| b'*'
		)
	}) {
		return false;
	}

	!matches!(Bytes.last(), Some(b' ' | b'.'))
}

/// Whether a component stem is a reserved DOS device name.
#[cfg(windows)]
fn Reserved(Name:&std::ffi::OsStr) -> bool {
	const Names:[&str; 22] = [
		"AUX", "NUL", "PRN", "CON", "COM1", "COM2", "COM3", "COM4", "COM5",
		"COM6", "COM7", "COM8", "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5",
		"LPT6", "LPT7", "LPT8", "LPT9",
	];

	let Some(Stem) = Path::new(Name).file_stem().and_then(|Each| Each.to_str())
	else {
		return false;
	};

	let Trimmed = Stem.trim_end_matches([' ', '.']);

	Trimmed.len() <= 4
		&& Names.iter().any(|Each| Trimmed.eq_ignore_ascii_case(Each))
}

/// A Windows `OsStr` length in UTF-16 code units.
#[cfg(windows)]
fn Wide(Text:&std::ffi::OsStr) -> usize {
	use std::os::windows::ffi::OsStrExt;

	Text.encode_wide().count()
}
