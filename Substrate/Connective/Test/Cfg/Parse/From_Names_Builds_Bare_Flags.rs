//! # Connective::Test::Cfg::From_Names_Builds_Bare_Flags

#[test]
fn Fn() {

	let Set = Cfg::From_Names(&["alpha", "beta", ""]);

	assert_eq!(Set.Len(), 2);

	assert!(Set.Has("alpha"));

	assert!(Set.Has("beta"));

	assert!(!Set.Matches(""));
}

use Compositional::Cfg::Cfg::CfgCfg as Cfg;
