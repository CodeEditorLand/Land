//! # Build::Build::Value: Build::Value

impl Build {
	/// Add an enabled cfg flag with a value, replacing an earlier setting.
	pub fn Value(&mut self, Key: &str, Value: &str) -> &mut Self {
		match self.Cfg.iter_mut().find(|(Each, _)| Each == Key) {
			Some((_, Existing)) => *Existing = Some(Value.to_string()),

			None => self.Cfg.push((Key.to_string(), Some(Value.to_string()))),
		}

		self
	}
}

use super::BuildBuild as Build;
