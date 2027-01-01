//! # Build::Build::Watch: Build::Watch

impl Build {
	/// Add a watched path, ignoring a duplicate.
	pub fn Watch(&mut self, Path: &str) -> &mut Self {
		if !self.Rerun.iter().any(|Each| Each == Path) {
			self.Rerun.push(Path.to_string());
		}

		self
	}
}

use super::BuildBuild as Build;
