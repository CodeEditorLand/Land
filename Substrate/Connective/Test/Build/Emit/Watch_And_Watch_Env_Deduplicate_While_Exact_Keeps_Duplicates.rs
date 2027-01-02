//! # Connective::Test::Build::Watch_And_Watch_Env_Deduplicate_While_Exact_Keeps_Duplicates: watch and watch env deduplicate while exact keeps duplicates

#[test]
fn Fn() {
	let mut Record = Build::New();

	Record.Watch("Source/Build.rs");

	Record.Watch("Source/Build.rs");

	Record.Watch_Env("LAND_ROOT");

	Record.Watch_Env("LAND_ROOT");

	assert_eq!(Record.Rerun, vec!["Source/Build.rs"]);

	assert_eq!(Record.Env_Watch, vec!["LAND_ROOT"]);

	Record.Watch_Exact("Source/Build.rs");

	Record.Watch_Env_Exact("LAND_ROOT");

	assert_eq!(Record.Rerun, vec!["Source/Build.rs", "Source/Build.rs"]);

	assert_eq!(Record.Env_Watch, vec!["LAND_ROOT", "LAND_ROOT"]);

	assert_eq!(Record.Len(), 4);

	assert!(!Record.Is_Empty());
}

use Compositional::{
	Build::Build::BuildBuild as Build,
	Cfg::Cfg::CfgCfg as Cfg,
};
