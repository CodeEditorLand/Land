//! # Connective::Test::Build::From_Cfg_Adds_Flags_Values_And_Checks: from cfg adds flags values and checks

#[test]
fn Fn() {
	let mut Set = Cfg::New();

	Set.Flag("feature_b");

	Set.Flag("feature_a");

	Set.Value("mode", "fast");

	let mut Record = Build::New();

	Record.From_Cfg(&Set);

	assert_eq!(
		Record.Cfg,
		vec![
			(String::from("feature_a"), None),
			(String::from("feature_b"), None),
			(String::from("mode"), Some(String::from("fast"))),
		]
	);

	assert_eq!(Record.Check, vec!["feature_a", "feature_b", "mode"]);

	assert_eq!(
		Record.Lines(),
		vec![
			String::from("cargo:rustc-cfg=feature_a"),
			String::from("cargo:rustc-cfg=feature_b"),
			String::from("cargo:rustc-cfg=mode=\"fast\""),
			String::from("cargo:rustc-check-cfg=cfg(feature_a)"),
			String::from("cargo:rustc-check-cfg=cfg(feature_b)"),
			String::from("cargo:rustc-check-cfg=cfg(mode)"),
		]
	);
}

use Compositional::{
	Build::Build::BuildBuild as Build,
	Cfg::Cfg::CfgCfg as Cfg,
};
