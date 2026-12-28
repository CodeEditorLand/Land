//! # Cfg::Cfg::Has: Cfg::Has

impl Cfg {

	/// Whether a bare flag is present.
	pub fn Has(&self, Name:&str) -> bool {
		self.Flags.get(Name).is_some_and(Option::is_none)
	}
}

use super::Struct as Cfg;
