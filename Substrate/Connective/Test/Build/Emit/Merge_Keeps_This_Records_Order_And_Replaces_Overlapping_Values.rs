//! # Connective::Test::Build::Merge_Keeps_This_Records_Order_And_Replaces_Overlapping_Values: merge keeps this record's order and replaces overlapping values

#[test]
fn Fn() {
	let mut Left = Build::New();

	Left.Watch("Source/Left.rs");

	Left.Watch_Env("LEFT_ROOT");

	Left.Set("SHARED", "left");

	Left.Flag("feature_left");

	Left.Warn("left warning");

	let mut Right = Build::New();

	Right.Watch("Source/Left.rs");

	Right.Watch("Source/Right.rs");

	Right.Watch_Env("LEFT_ROOT");

	Right.Watch_Env("RIGHT_ROOT");

	Right.Set("SHARED", "right");

	Right.Set("RIGHT_ONLY", "yes");

	Right.Value("feature_left", "on");

	Right.Flag("feature_right");

	Right.Check("feature_right");

	Right.Warn("left warning");

	Right.Warn("right warning");

	Left.Merge(&Right);

	assert_eq!(Left.Rerun, vec!["Source/Left.rs", "Source/Right.rs"]);

	assert_eq!(Left.Env_Watch, vec!["LEFT_ROOT", "RIGHT_ROOT"]);

	assert_eq!(
		Left.Env,
		vec![
			(String::from("SHARED"), String::from("right")),
			(String::from("RIGHT_ONLY"), String::from("yes")),
		]
	);

	assert_eq!(
		Left.Cfg,
		vec![
			(String::from("feature_left"), Some(String::from("on"))),
			(String::from("feature_right"), None),
		]
	);

	assert_eq!(Left.Check, vec!["feature_right"]);

	assert_eq!(Left.Warning, vec!["left warning", "right warning"]);
}

use Compositional::{
	Build::Build::BuildBuild as Build,
	Cfg::Cfg::CfgCfg as Cfg,
};
