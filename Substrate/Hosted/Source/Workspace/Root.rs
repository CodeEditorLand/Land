//! # Hosted::Workspace::Root: the Land workspace root above a start directory
//!
//! ## Contract
//!
//! - `MARKER` (`pnpm-workspace.yaml`) is the one Land-root marker file;
//!   `Has_Marker(Dir)` reports whether it is a file directly under `Dir`.
//! - `Walk(Start) -> Option<PathBuf>`: the nearest ancestor of `Start`
//!   (including `Start`) holding `MARKER`.
//! - `Walk_Where(Start, Check) -> Option<PathBuf>`: the nearest ancestor of
//!   `Start` satisfying `Check`; callers with extra root constraints (for
//!   example also requiring an `Element` directory) pass their predicate rather
//!   than repeating the ancestor walk.
//! - `MUST` return the first matching ancestor, never its parent.
//!
//! ## Limits
//!
//! - Ancestor walk only; it does not canonicalize, read manifests, or treat a
//!   directory marker as present (`is_file` only). Cargo `[workspace]` detection
//!   stays in `Hosted::File::Reads::Workspace_Root`.

/// The one file whose presence marks the Land workspace root.
pub const MARKER: &str = "pnpm-workspace.yaml";

/// Whether `Dir` directly holds the Land-root marker file.
pub fn Has_Marker(Dir: &Path) -> bool { Dir.join(MARKER).is_file() }

/// The nearest ancestor of `Start` satisfying `Check`.
pub fn Walk_Where(Start: &Path, Check: &dyn Fn(&Path) -> bool) -> Option<PathBuf> {
	Start.ancestors().find(|Each| Check(Each)).map(Path::to_path_buf)
}

/// The nearest ancestor of `Start` holding the Land-root marker file.
pub fn Walk(Start: &Path) -> Option<PathBuf> {
	Walk_Where(Start, &|Dir| Has_Marker(Dir))
}

#[cfg(test)]
mod Test {
	/// The marker walk finds the nearest ancestor whose marker is a file, ignores
	/// a directory with the marker name, and honours the caller's predicate.
	#[test]
	fn walks_to_nearest_marker_and_respects_predicate() {
		let Base = std::env::temp_dir().join(format!(
			"land-workspace-root-{}-{}",
			std::process::id(),
			std::time::SystemTime::now()
				.duration_since(std::time::UNIX_EPOCH)
				.map(|Each| Each.as_nanos())
				.unwrap_or(0)
		));

		let Root = Base.join("Root");

		let Nested = Root.join("A/B");

		std::fs::create_dir_all(&Nested).expect("nested dir");

		assert_eq!(super::Walk(&Nested), None, "no marker yields None");

		std::fs::create_dir_all(Root.join(super::MARKER)).expect("marker dir");

		assert_eq!(
			super::Walk(&Nested),
			None,
			"a directory with the marker name is not a marker"
		);

		std::fs::remove_dir(Root.join(super::MARKER)).expect("remove marker dir");

		std::fs::write(Root.join(super::MARKER), "packages:\n").expect("marker");

		assert_eq!(super::Walk(&Nested), Some(Root.clone()));

		assert!(super::Has_Marker(&Root));

		assert_eq!(
			super::Walk_Where(&Nested, &|Dir| Dir.join("Element").is_dir()),
			None
		);

		std::fs::create_dir_all(Root.join("Element")).expect("element dir");

		assert_eq!(
			super::Walk_Where(&Nested, &|Dir| {
				super::Has_Marker(Dir) && Dir.join("Element").is_dir()
			}),
			Some(Root.clone())
		);

		let _ = std::fs::remove_dir_all(&Base);
	}
}

use std::path::{Path, PathBuf};
