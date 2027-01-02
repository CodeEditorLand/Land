//! # Connective::Test::Cfg::Capability_Name_Uses_The_Prefix: capability name uses the prefix

#[test]
fn Fn() {
	assert_eq!(
		Compositional::Cfg::Capability::Capability_Name::Fn("window"),
		"land_cap_window"
	);
}

use Compositional::Cfg::Cfg::CfgCfg as Cfg;
