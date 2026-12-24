//! # Cfg::Cfg::Has: Cfg::Has

use super::Struct as Cfg;

impl Cfg {
	/// Whether a bare flag is present.
	pub fn Has(&self, Name:&str) -> bool {
		self.Flags.get(Name).is_some_and(Option::is_none)
}
}
