//! # Connective::Test::Build::Lines_Render_In_Stable_Category_Order: lines render in stable category order

#[test]
fn Fn() {
	let mut Record = Build::New();

	Record.Warn("careful");

	Record.Check("feature_a");

	Record.Value("mode", "fast");

	Record.Flag("alpha");

	Record.Set("LAND_MODE", "release");

	Record.Watch_Env("LAND_ROOT");

	Record.Watch("Source/Build.rs");

	let Expected = vec![
		String::from("cargo:rerun-if-changed=Source/Build.rs"),
		String::from("cargo:rerun-if-env-changed=LAND_ROOT"),
		String::from("cargo:rustc-env=LAND_MODE=release"),
		String::from("cargo:rustc-cfg=mode=\"fast\""),
		String::from("cargo:rustc-cfg=alpha"),
		String::from("cargo:rustc-check-cfg=cfg(feature_a)"),
		String::from("cargo:warning=careful"),
	];

	assert_eq!(Record.Lines(), Expected);

	assert_eq!(Record.Text(), Expected.join("\n"));
}

use Compositional::{
	Build::Build::BuildBuild as Build,
	Cfg::Cfg::CfgCfg as Cfg,
};
