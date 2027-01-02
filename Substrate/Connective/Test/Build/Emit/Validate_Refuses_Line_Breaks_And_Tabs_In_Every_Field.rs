//! # Connective::Test::Build::Validate_Refuses_Line_Breaks_And_Tabs_In_Every_Field: validate refuses line breaks and tabs in every field

#[test]
fn Fn() {
	let Cases: Vec<(&str, Build)> = vec![
		("build watch path", {
			let mut Record = Build::New();

			Record.Watch("Source/Build.rs\ncargo:warning=injected");

			Record
		}),
		("build env watch", {
			let mut Record = Build::New();

			Record.Watch_Env("LAND\tROOT");

			Record
		}),
		("build environment", {
			let mut Record = Build::New();

			Record.Set("LAND_MODE", "release\ncargo:warning=injected");

			Record
		}),
		("build cfg", {
			let mut Record = Build::New();

			Record.Value("mode", "fast\t");

			Record
		}),
		("build check cfg", {
			let mut Record = Build::New();

			Record.Check("feature_a\r");

			Record
		}),
		("build warning", {
			let mut Record = Build::New();

			Record.Warn("first line\nsecond line");

			Record
		}),
	];

	for (Expected, Record) in Cases {
		let Error = Record.Validate().unwrap_err();

		assert!(
			Error.contains(Expected),
			"error `{Error}` did not mention `{Expected}`"
		);

		assert!(Error.contains("line break or tab"));
	}

	let mut Record = Build::New();

	Record.Set("LAND_MODE", "release\ninjected");

	assert!(Build::Parse(&Record.Text()).is_err());
}

use Compositional::{
	Build::Build::BuildBuild as Build,
	Cfg::Cfg::CfgCfg as Cfg,
};
