//! # Connective::Test::Cfg::Names_Are_Sorted

#[test]
fn Fn() {

	assert_eq!(
		Cfg::From_Names(&["beta", "alpha", "gamma"]).Names(),

		vec!["alpha", "beta", "gamma"]
	);
}

use Compositional::Cfg::Cfg::CfgCfg as Cfg;
