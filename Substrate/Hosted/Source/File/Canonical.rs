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
pub fn Fn(Path:&Path) -> PathBuf {

	match std::fs::canonicalize(Path) {
		Ok(At) => Simplified::Fn(At),

		Err(_) => Path.to_path_buf(),
	}
}

use std::path::{Path, PathBuf};
