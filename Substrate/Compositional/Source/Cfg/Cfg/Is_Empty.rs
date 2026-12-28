//! # Cfg::Cfg::Is_Empty: Cfg::Is_Empty

impl Cfg {

	/// Whether the set contains no flags.
	pub fn Is_Empty(&self) -> bool { self.Flags.is_empty() }
}

use super::Struct as Cfg;
