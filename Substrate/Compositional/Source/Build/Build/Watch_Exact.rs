//! # Build::Build::Watch_Exact: Build::Watch_Exact

impl Build {
	/// Add a watched path exactly as given, keeping duplicates.
	pub fn Watch_Exact(&mut self, Path: &str) -> &mut Self {
		self.Rerun.push(Path.to_string());

		self
	}
}

use super::BuildBuild as Build;
