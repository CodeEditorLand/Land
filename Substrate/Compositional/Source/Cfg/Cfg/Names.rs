//! # Cfg::Cfg::Names: Cfg::Names

impl Cfg {

	/// The flag names in sorted order.
	pub fn Names(&self) -> Vec<&str> {
		self.Flags.keys().map(String::as_str).collect()
	}
}

use super::Struct as Cfg;
