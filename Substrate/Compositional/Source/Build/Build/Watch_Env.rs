//! # Build::Build::Watch_Env: Build::Watch_Env

impl Build {
	/// Add a watched environment name, ignoring a duplicate.
	pub fn Watch_Env(&mut self, Name: &str) -> &mut Self {
		if !self.Env_Watch.iter().any(|Each| Each == Name) {
			self.Env_Watch.push(Name.to_string());
		}

		self
	}
}

use super::BuildBuild as Build;
