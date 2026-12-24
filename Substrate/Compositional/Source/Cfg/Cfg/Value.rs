//! # Cfg::Cfg::Value: Cfg::Value

use super::Struct as Cfg;

impl Cfg {
	/// Add a flag with a value.
	pub fn Value(&mut self, Name:&str, Value:&str) -> &mut Self {
		if !Name.is_empty() {
			self.Flags.insert(Name.to_string(), Some(Value.to_string()));
		}

		self
}
}
