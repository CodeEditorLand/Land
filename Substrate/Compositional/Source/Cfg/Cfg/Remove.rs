//! # Cfg::Cfg::Remove: Cfg::Remove

impl Cfg {

	/// Remove a flag if present.
	pub fn Remove(&mut self, Name:&str) -> &mut Self {
		self.Flags.remove(Name);

		self
	}
}

use super::Struct as Cfg;
