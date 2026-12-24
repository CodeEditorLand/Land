//! # Cfg::Cfg::Remove: Cfg::Remove

use super::Struct as Cfg;

impl Cfg {
	/// Remove a flag if present.
	pub fn Remove(&mut self, Name:&str) -> &mut Self {
		self.Flags.remove(Name);

		self
}
}
