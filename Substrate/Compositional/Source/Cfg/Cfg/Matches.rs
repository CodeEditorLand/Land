//! # Cfg::Cfg::Matches: Cfg::Matches

impl Cfg {
	/// Whether a flag is present, bare or with a value.
	pub fn Matches(&self, Name: &str) -> bool { self.Flags.contains_key(Name) }
}

use super::CfgCfg as Cfg;
