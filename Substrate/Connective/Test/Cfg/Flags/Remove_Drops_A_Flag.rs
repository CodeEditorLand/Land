//! # Connective::Test::Cfg::Remove_Drops_A_Flag: remove drops a flag

#[test]
fn Fn() {
	let mut Set = Cfg::From_Names(&["alpha", "beta"]);

	Set.Remove("alpha");

	assert!(!Set.Matches("alpha"));

	assert!(Set.Has("beta"));
}

use Compositional::Cfg::Cfg::CfgCfg as Cfg;
