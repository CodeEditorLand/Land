//! # Build::Build::Check: Build::Check

impl Build {

	/// Add a known cfg name for `rustc-check-cfg`, ignoring a duplicate.
	pub fn Check(&mut self, Name:&str) -> &mut Self {
		if !self.Check.iter().any(|Each| Each == Name) {
			self.Check.push(Name.to_string());
		}

		self
	}
}

use super::BuildBuild as Build;
