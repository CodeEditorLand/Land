//! # Build::Build::Len: Build::Len

impl Build {

	/// Number of recorded directives across every category.
	pub fn Len(&self) -> usize {
		self.Rerun.len()

			+ self.Env_Watch.len()

			+ self.Env.len()

			+ self.Cfg.len()

			+ self.Check.len()

			+ self.Warning.len()
	}
}

use super::BuildBuild as Build;
