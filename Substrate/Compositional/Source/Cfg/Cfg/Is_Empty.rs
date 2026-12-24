//! # Cfg::Cfg::Is_Empty: Cfg::Is_Empty

use super::Struct as Cfg;

impl Cfg {
	/// Whether the set contains no flags.
	pub fn Is_Empty(&self) -> bool { self.Flags.is_empty() }
}
