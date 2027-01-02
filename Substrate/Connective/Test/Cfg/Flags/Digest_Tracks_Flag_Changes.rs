//! # Connective::Test::Cfg::Digest_Tracks_Flag_Changes: digest tracks flag changes

#[test]
fn Fn() {
	let mut Set = Cfg::From_Names(&["alpha"]);

	let Before = Set.Digest();

	Set.Flag("beta");

	assert_ne!(Before, Set.Digest());

	assert_eq!(Set.Digest(), Cfg::From_Names(&["alpha", "beta"]).Digest());
}

use Compositional::Cfg::Cfg::CfgCfg as Cfg;
