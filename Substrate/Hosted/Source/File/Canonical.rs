//! # Hosted::File::Reads::Canonical: canonicalise with fallback
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> PathBuf`: canonicalises, falling back to `<Path>` itself
//!   when it cannot.
//! - `Resolve(<Path>) -> io::Result<PathBuf>`: canonicalises and simplifies a
//!   safe Windows verbatim disk prefix, propagating the OS error when the path
//!   cannot be resolved.
//! - `Simplify(<PathBuf>) -> PathBuf`: simplifies a safe Windows verbatim disk
//!   prefix on an already-canonical path without touching the filesystem.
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

#[path = "Canonical/Reserved.rs"]
mod Reserved;

#[path = "Canonical/Simplified.rs"]
mod Simplified;

#[cfg(windows)]
#[path = "Canonical/Strip.rs"]
mod Strip;

#[cfg(windows)]
#[path = "Canonical/Valid.rs"]
mod Valid;

#[cfg(windows)]
#[path = "Canonical/Wide.rs"]
mod Wide;

/// Canonicalises `Path`, falling back to the path itself when it cannot.
pub fn Fn(Path: &Path) -> PathBuf {
	match Resolve(Path) {
		Ok(At) => At,

		Err(_) => Path.to_path_buf(),
	}
}

/// Canonicalises `Path` and simplifies a safe Windows verbatim disk prefix,
/// returning the OS error when the path cannot be resolved.
pub fn Resolve(Path: &Path) -> std::io::Result<PathBuf> {
	std::fs::canonicalize(Path).map(Simplified::Fn)
}

/// Simplifies a safe Windows verbatim disk prefix on an already-canonical path.
pub fn Simplify(Path: PathBuf) -> PathBuf { Simplified::Fn(Path) }

use std::path::{Path, PathBuf};
