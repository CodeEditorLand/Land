//! # Connective::Test::Build::Text_Parse_And_Digest_Round_Trip: text parse and digest round trip

#[test]
fn Fn() {
	let mut Original = Build::New();

	Original.Watch("Source/Build.rs");

	Original.Watch("Source/Cfg.rs");

	Original.Watch_Env("LAND_ROOT");

	Original.Set("LAND_MODE", "release");

	Original.Set("LAND_PAIR", "left=right");

	Original.Flag("feature_a");

	Original.Value("mode", "fast");

	Original.Check("feature_a");

	Original.Check("mode");

	Original.Warn("build is experimental");

	Original.Validate().unwrap();

	let Text = Original.Text();

	let Parsed = Build::Parse(&Text).unwrap();

	assert_eq!(Parsed, Original);

	assert_eq!(Parsed.Text(), Text);

	assert_eq!(Parsed.Digest(), Original.Digest());

	assert_eq!(
		Parsed.Digest(),
		Compositional::Graph::Fold::Digest_Of::Fn(&Text)
	);
}

use Compositional::{
	Build::Build::BuildBuild as Build,
	Cfg::Cfg::CfgCfg as Cfg,
};
