//! # Connective::Test::Cfg::Check_Lines_Parse_Back_To_Bare_Flags: check lines parse back to bare flags

#[test]
fn Fn() {
	let mut Original = Cfg::New();

	Original.Flag("alpha");

	Original.Flag("beta");

	let Text = Original.Check_Text();

	let Parsed = Cfg::Parse_Check(&Text).unwrap();

	assert!(Parsed.Has("alpha"));

	assert!(Parsed.Has("beta"));

	assert_eq!(Parsed.Len(), 2);
}

use Compositional::Cfg::Cfg::CfgCfg as Cfg;
