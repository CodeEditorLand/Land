//! # Cfg::Cfg::Len: Cfg::Len

use super::Struct as Cfg;

impl Cfg {
	/// Number of flags in the set.
	pub fn Len(&self) -> usize { self.Flags.len() }
}
