//! # Cfg::Cfg::Flag: Cfg::Flag

impl Cfg {

	/// Add a bare flag.
	pub fn Flag(&mut self, Name:&str) -> &mut Self {
		if !Name.is_empty() {
			self.Flags.insert(Name.to_string(), None);
		}

		self
	}
}

use super::Struct as Cfg;
