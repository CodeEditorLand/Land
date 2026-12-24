//! # Build::Build::Watch_Env_Exact: Build::Watch_Env_Exact

use super::Struct as Build;

impl Build {
	/// Add a watched environment name exactly as given, keeping duplicates.
	pub fn Watch_Env_Exact(&mut self, Name:&str) -> &mut Self {
		self.Env_Watch.push(Name.to_string());

		self
	}
}
