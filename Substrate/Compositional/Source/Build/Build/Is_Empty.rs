//! # Build::Build::Is_Empty: Build::Is_Empty

impl Build {

	/// Whether the record names no input at all.
	pub fn Is_Empty(&self) -> bool {
		self.Rerun.is_empty()

			&& self.Env_Watch.is_empty()

			&& self.Env.is_empty()

			&& self.Cfg.is_empty()

			&& self.Check.is_empty()

			&& self.Warning.is_empty()
	}
}

use super::BuildBuild as Build;
