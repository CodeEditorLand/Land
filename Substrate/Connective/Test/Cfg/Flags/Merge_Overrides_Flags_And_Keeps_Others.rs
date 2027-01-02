//! # Connective::Test::Cfg::Merge_Overrides_Flags_And_Keeps_Others: merge overrides flags and keeps others

#[test]
fn Fn() {
	let mut Left = Cfg::New();

	Left.Flag("alpha").Value("mode", "slow");

	let mut Right = Cfg::New();

	Right.Flag("beta").Value("mode", "fast");

	Left.Merge(&Right);

	assert!(Left.Has("alpha"));

	assert!(Left.Has("beta"));

	assert_eq!(Left.Get("mode"), Some("fast"));
}

use Compositional::Cfg::Cfg::CfgCfg as Cfg;
