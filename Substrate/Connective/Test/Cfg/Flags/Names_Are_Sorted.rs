//! # Connective::Test::Cfg::Names_Are_Sorted

use Compositional::Cfg::Cfg::Struct as Cfg;

#[test]
fn Fn() {
	assert_eq!(
		Cfg::From_Names(&["beta", "alpha", "gamma"]).Names(),
		vec!["alpha", "beta", "gamma"]
	);
}
