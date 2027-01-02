//! # Hosted::Platform::Resolve_Alias: resolve junctions, symlinks and aliases
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> io::Result<PathBuf>`: resolves an existing path through the
//!   OS real-path call and simplifies a safe Windows verbatim disk prefix
//!   through `File::Reads::Canonical::Resolve`. Junctions, symlinks, 8.3 short names
//!   and drive-letter casing collapse to the physical spelling; an unresolvable
//!   path returns the OS error instead of the original spelling.
//! - `Same(<Left>, <Right>) -> bool`: true only when both paths resolve and
//!   their `Path_Key::Fn` keys are equal (case-folded where the target folds
//!   path case).
//!
//! ## Limits
//!
//! - Requires both paths to exist for `Fn`/`Same`; use `Path_Key::Fn` to
//!   compare a not-yet-created path through its longest existing ancestor.
//! - A UNC verbatim path, reserved device name, trailing dot/space or path over
//!   the legacy Windows length limit keeps its verbatim prefix when the regular
//!   form would name a different file (see `File::Reads::Canonical`).

/// Resolves `At` to its physical path, simplifying a safe verbatim prefix.
pub fn Fn(At: &Path) -> std::io::Result<PathBuf> {
	crate::File::Reads::Canonical::Resolve(At)
}

/// Whether `Left` and `Right` both resolve and name the same path.
pub fn Same(Left: &Path, Right: &Path) -> bool {
	match (Fn(Left), Fn(Right)) {
		(Ok(Left_Real), Ok(Right_Real)) => {
			super::Path_Key::Fn(&Left_Real) == super::Path_Key::Fn(&Right_Real)
		},

		_ => false,
	}
}

use std::path::{Path, PathBuf};
