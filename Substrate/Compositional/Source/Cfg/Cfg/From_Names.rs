//! # Cfg::Cfg::From_Names: Cfg::From_Names

impl Cfg {
	/// Build a cfg set with one bare flag per name.
	pub fn From_Names(Names: &[&str]) -> Self {
		let mut Cfg = Self::New();

		for Name in Names {
			Cfg.Flag(Name);
		}

		Cfg
	}
}

use super::CfgCfg as Cfg;
