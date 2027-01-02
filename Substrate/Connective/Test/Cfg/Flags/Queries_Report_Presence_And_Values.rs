//! # Connective::Test::Cfg::Queries_Report_Presence_And_Values: queries report presence and values

#[test]
fn Fn() {
	let mut Set = Cfg::New();

	assert!(Set.Is_Empty());

	Set.Value("mode", "fast").Flag("alpha");

	assert!(!Set.Is_Empty());

	assert_eq!(Set.Len(), 2);

	assert!(Set.Matches("mode"));

	assert!(Set.Equals("mode", "fast"));

	assert!(!Set.Equals("mode", "slow"));

	assert!(!Set.Has("mode"));

	assert_eq!(Set.Get("alpha"), None);
}

use Compositional::Cfg::Cfg::CfgCfg as Cfg;
