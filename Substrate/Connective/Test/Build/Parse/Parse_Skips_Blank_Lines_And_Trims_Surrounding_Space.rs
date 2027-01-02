//! # Connective::Test::Build::Parse_Skips_Blank_Lines_And_Trims_Surrounding_Space: parse skips blank lines and trims surrounding space

#[test]
fn Fn() {
	let Parsed = Build::Parse(
		"\n  cargo:rerun-if-changed=Source/Build.rs  \n\n  \
		 cargo:warning=hello  \n",
	)
	.unwrap();

	assert_eq!(Parsed.Rerun, vec!["Source/Build.rs"]);

	assert_eq!(Parsed.Warning, vec!["hello"]);
}

use Compositional::{
	Build::Build::BuildBuild as Build,
	Cfg::Cfg::CfgCfg as Cfg,
};
