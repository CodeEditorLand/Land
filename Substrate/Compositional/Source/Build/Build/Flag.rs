//! # Build::Build::Flag: Build::Flag

impl Build {

	/// Add an enabled cfg flag, replacing an earlier setting for the key.
	pub fn Flag(&mut self, Key:&str) -> &mut Self {
		match self.Cfg.iter_mut().find(|(Each, _)| Each == Key) {
			Some((_, Existing)) => *Existing = None,

			None => self.Cfg.push((Key.to_string(), None)),
		}

		self
	}
}

use super::BuildBuild as Build;
