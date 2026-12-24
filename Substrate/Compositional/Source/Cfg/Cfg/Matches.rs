//! # Cfg::Cfg::Matches: Cfg::Matches

use super::Struct as Cfg;

impl Cfg {
	/// Whether a flag is present, bare or with a value.
	pub fn Matches(&self, Name:&str) -> bool { self.Flags.contains_key(Name) }
}
