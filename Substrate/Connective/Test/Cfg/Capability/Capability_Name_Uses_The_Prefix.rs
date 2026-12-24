//! # Connective::Test::Cfg::Capability_Name_Uses_The_Prefix

use Compositional::Cfg::Cfg::Struct as Cfg;

#[test]
fn Fn() {
	assert_eq!(
		Compositional::Cfg::Capability::Capability_Name::Fn("window"),
		"land_cap_window"
	);
}
