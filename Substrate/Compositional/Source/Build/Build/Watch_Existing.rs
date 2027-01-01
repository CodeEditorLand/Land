//! # Build::Build::Watch_Existing: Build::Watch_Existing

impl Build {

	/// Add a watched path only when it exists on disk, ignoring a duplicate.
	///
	/// Cargo treats a declared `rerun-if-changed` path that does not exist as
	/// stale on every build, so an optional or generated input (an unseeded
	/// store, a protocol before its codegen runs, a generated table) must not
	/// be watched until it exists. A path that is present is recorded exactly
	/// like `Watch`.
	pub fn Watch_Existing(&mut self, Path:&str) -> &mut Self {
		if !std::path::Path::new(Path).exists() {
			return self;
		}

		self.Watch(Path)
	}
}

use super::BuildBuild as Build;
