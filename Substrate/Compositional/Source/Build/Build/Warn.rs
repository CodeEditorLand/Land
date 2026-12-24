//! # Build::Build::Warn: Build::Warn

use super::Struct as Build;

impl Build {
	/// Add a build-script warning, ignoring a duplicate.
	pub fn Warn(&mut self, Message:&str) -> &mut Self {
		if !self.Warning.iter().any(|Each| Each == Message) {
			self.Warning.push(Message.to_string());
		}

		self
	}
}
