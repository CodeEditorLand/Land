//! # Connective::Test::Cfg::Names_Are_Sorted: names are sorted

#[test]
fn Fn() {
	assert_eq!(
		Cfg::From_Names(&["beta", "alpha", "gamma"]).Names(),
		vec!["alpha", "beta", "gamma"]
	);
}

use Compositional::Cfg::Cfg::CfgCfg as Cfg;
