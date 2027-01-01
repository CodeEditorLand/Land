//! # Cfg::Cfg::Get: Cfg::Get

impl Cfg {
	/// The value bound to `Name`, or `None` when absent or bare.
	pub fn Get(&self, Name: &str) -> Option<&str> {
		self.Flags.get(Name).and_then(|Each| Each.as_deref())
	}
}

use super::CfgCfg as Cfg;
