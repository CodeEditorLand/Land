//! # Connective::Test::Build::Set_Flag_Value_Check_And_Warn_Replace_Or_Deduplicate: set, flag, value, check and warn replace or deduplicate as declared

#[test]
fn Fn() {
	let mut Record = Build::New();

	Record.Set("LAND_MODE", "first");

	Record.Set("LAND_MODE", "second");

	Record.Flag("feature_a");

	Record.Value("feature_a", "on");

	Record.Flag("feature_a");

	Record.Value("feature_b", "fast");

	Record.Value("feature_b", "slow");

	Record.Check("feature_a");

	Record.Check("feature_a");

	Record.Warn("first warning");

	Record.Warn("first warning");

	assert_eq!(
		Record.Env,
		vec![(String::from("LAND_MODE"), String::from("second"))]
	);

	assert_eq!(
		Record.Cfg,
		vec![
			(String::from("feature_a"), None),
			(String::from("feature_b"), Some(String::from("slow"))),
		]
	);

	assert_eq!(Record.Check, vec!["feature_a"]);

	assert_eq!(Record.Warning, vec!["first warning"]);
}

use Compositional::{
	Build::Build::BuildBuild as Build,
	Cfg::Cfg::CfgCfg as Cfg,
};
