//! # Connective::Test::Build: Cargo directive rendering, merging and validation
//!
//! ## Contract
//!
//! - `Build::Watch`/`Watch_Env` MUST deduplicate, while `Watch_Exact`/
//!   `Watch_Env_Exact` MUST append without deduplicating; `Len()` MUST count
//!   every recorded entry.
//! - `Set(<Key>, <Value>)` MUST replace an existing environment value;
//!   `Flag`/`Value`/`Check`/`Warn` MUST deduplicate or replace as tested.
//! - `Lines()` MUST render directives in the fixed category order: rerun
//!   changed, rerun env changed, rustc-env, rustc-cfg (flags before values),
//!   check-cfg, warning; `Text()` MUST join them with newlines.
//! - `Build::Parse(<Text>)` MUST skip blank lines and trim surrounding space,
//!   MUST round-trip `Text()` and `Digest()`, and MUST refuse unknown or
//!   malformed directives with an error (mechanism: `Result`).
//! - `From_Cfg(<Cfg>)` MUST add every flag and value as cfg lines and every
//!   name as a check-cfg line.
//! - `Merge(<Other>)` MUST keep this record's order, deduplicate rerun and
//!   env-watch lists, and let `<Other>` replace overlapping values.
//! - `Validate()` MUST refuse a line break, tab or carriage return in any
//!   field, naming the field in the error (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Tests cover fixed directive sets; they do not fuzz arbitrary field strings
//!   beyond the listed control characters.
//! - No process environment or Cargo invocation is exercised.
//!
//! Because: build scripts emit these lines to Cargo, so the rendered order and
//! the refusal of injected line breaks are the boundary.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use Compositional::{Build::Build, Cfg::Cfg};

#[test]
fn Watch_And_Watch_Env_Deduplicate_While_Exact_Keeps_Duplicates() {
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

#[test]
fn Set_Flag_Value_Check_And_Warn_Replace_Or_Deduplicate() {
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

#[test]
fn Lines_Render_In_Stable_Category_Order() {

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

#[test]
fn Text_Parse_And_Digest_Round_Trip() {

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

	assert_eq!(Parsed.Digest(), Compositional::Graph::Digest_Of(&Text));
}

#[test]
fn Parse_Skips_Blank_Lines_And_Trims_Surrounding_Space() {

	let Parsed = Build::Parse(
		"\n  cargo:rerun-if-changed=Source/Build.rs  \n\n  \
		 cargo:warning=hello  \n",
	)
	.unwrap();

	assert_eq!(Parsed.Rerun, vec!["Source/Build.rs"]);

	assert_eq!(Parsed.Warning, vec!["hello"]);
}

#[test]
fn Parse_Refuses_Unknown_And_Malformed_Directives() {

	assert!(Build::Parse("cargo:not-a-directive=x").is_err());

	assert!(Build::Parse("cargo:rustc-env=LAND_MODE").is_err());

	assert!(Build::Parse("cargo:rustc-check-cfg=feature_a").is_err());

	assert!(Build::Parse("cargo:rustc-check-cfg=cfg()").is_err());
}

#[test]
fn From_Cfg_Adds_Flags_Values_And_Checks() {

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

#[test]
fn Merge_Keeps_This_Records_Order_And_Replaces_Overlapping_Values() {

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

#[test]
fn Validate_Refuses_Line_Breaks_And_Tabs_In_Every_Field() {

	let Cases:Vec<(&str, Build)> = vec![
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

	let Text = Record.Text();

	assert!(Build::Parse(&Text).is_err());
}
