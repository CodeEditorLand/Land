//! # Connective::Test::Cfg::Cfg_Text_Round_Trips: cfg text round trips

#[test]
fn Fn() {
	let mut Original = Cfg::New();

	Original.Flag("alpha");

	Original.Value("mode", "fast");

	Original.Validate().unwrap();

	let Parsed = Cfg::Parse(&Original.Text()).unwrap();

	assert_eq!(Parsed, Original);

	assert!(Parsed.Has("alpha"));

	assert_eq!(Parsed.Get("mode"), Some("fast"));
}

use Compositional::Cfg::Cfg::CfgCfg as Cfg;
