//! # Build::Build::Set: Build::Set

impl Build {
	/// Add an environment value, replacing an earlier value for the key.
	pub fn Set(&mut self, Key: &str, Value: &str) -> &mut Self {
		match self.Env.iter_mut().find(|(Each, _)| Each == Key) {
			Some((_, Existing)) => *Existing = Value.to_string(),

			None => self.Env.push((Key.to_string(), Value.to_string())),
		}

		self
	}
}

use super::BuildBuild as Build;
