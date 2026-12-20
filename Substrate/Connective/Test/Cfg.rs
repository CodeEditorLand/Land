//! # Connective::Test::Cfg: cfg set round-trip, queries and capability names
//!
//! ## Contract
//!
//! - `Cfg::Text()`/`Cfg::Parse` MUST round-trip a validated cfg set and
//!   preserve `Has`/`Get` answers.
//! - `Check_Text()` MUST render check lines that `Parse_Check` parses back to
//!   bare flags with the same length.
//! - `Validate()` MUST refuse a flag containing a line break and MUST accept a
//!   clean set (mechanism: `Result`).
//! - `From_Names(<Slice>)` MUST build bare flags and skip the empty name.
//! - `Merge(<Other>)` MUST union flags and let `<Other>` override overlapping
//!   values.
//! - `Names()` MUST be sorted; `Remove(<Name>)` MUST drop only that flag.
//! - `Matches`, `Equals`, `Has`, `Get` and `Len` MUST report presence, value
//!   equality and count as tested; `Digest()` MUST change when a flag is added.
//! - `Capability_Name(<Name>)` MUST prefix `land_cap_`; `Capability_Feature`
//!   MUST convert PascalCase to snake_case; `Capability_Flag` MUST combine
//!   both; `Feature_From_Flag` MUST strip the `land_cap_` prefix and leave a
//!   non-prefixed name unchanged.
//!
//! ## Limits
//!
//! - Only the listed capability names are checked; arbitrary identifiers are
//!   not enumerated.
//! - No Cargo build or environment lookup is performed.
//!
//! Because: capability flags cross the Cargo feature boundary, so their naming
//! helpers are a single shared contract.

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

use Compositional::Cfg::Cfg;

#[test]
fn Cfg_Text_Round_Trips() {
	let mut Original = Cfg::New();

	Original.Flag("alpha");

	Original.Value("mode", "fast");

	Original.Validate().unwrap();

	let Parsed = Cfg::Parse(&Original.Text()).unwrap();

	assert_eq!(Parsed, Original);

	assert!(Parsed.Has("alpha"));

	assert_eq!(Parsed.Get("mode"), Some("fast"));
}

#[test]
fn Check_Lines_Parse_Back_To_Bare_Flags() {
	let mut Original = Cfg::New();

	Original.Flag("alpha");

	Original.Flag("beta");

	let Text = Original.Check_Text();

	let Parsed = Cfg::Parse_Check(&Text).unwrap();

	assert!(Parsed.Has("alpha"));

	assert!(Parsed.Has("beta"));

	assert_eq!(Parsed.Len(), 2);
}

#[test]
fn Validate_Refuses_Line_Breaks() {
	let mut Bad = Cfg::New();

	Bad.Flag("bad\nname");

	assert!(Bad.Validate().is_err());

	let mut Good = Cfg::New();

	Good.Flag("good");

	assert!(Good.Validate().is_ok());
}

#[test]
fn From_Names_Builds_Bare_Flags() {
	let Set = Cfg::From_Names(&["alpha", "beta", ""]);

	assert_eq!(Set.Len(), 2);

	assert!(Set.Has("alpha"));

	assert!(Set.Has("beta"));

	assert!(!Set.Matches(""));
}

#[test]
fn Merge_Overrides_Flags_And_Keeps_Others() {
	let mut Left = Cfg::New();

	Left.Flag("alpha").Value("mode", "slow");

	let mut Right = Cfg::New();

	Right.Flag("beta").Value("mode", "fast");

	Left.Merge(&Right);

	assert!(Left.Has("alpha"));

	assert!(Left.Has("beta"));

	assert_eq!(Left.Get("mode"), Some("fast"));
}

#[test]
fn Names_Are_Sorted() {
	let Set = Cfg::From_Names(&["beta", "alpha", "gamma"]);

	assert_eq!(Set.Names(), vec!["alpha", "beta", "gamma"]);
}

#[test]
fn Remove_Drops_A_Flag() {
	let mut Set = Cfg::From_Names(&["alpha", "beta"]);

	Set.Remove("alpha");

	assert!(!Set.Matches("alpha"));

	assert!(Set.Has("beta"));
}

#[test]
fn Queries_Report_Presence_And_Values() {
	let mut Set = Cfg::New();

	assert!(Set.Is_Empty());

	Set.Value("mode", "fast").Flag("alpha");

	assert!(!Set.Is_Empty());

	assert_eq!(Set.Len(), 2);

	assert!(Set.Matches("mode"));

	assert!(Set.Equals("mode", "fast"));

	assert!(!Set.Equals("mode", "slow"));

	assert!(!Set.Has("mode"));

	assert_eq!(Set.Get("alpha"), None);
}

#[test]
fn Digest_Tracks_Flag_Changes() {
	let mut Set = Cfg::From_Names(&["alpha"]);

	let Before = Set.Digest();

	Set.Flag("beta");

	assert_ne!(Before, Set.Digest());

	assert_eq!(Set.Digest(), Cfg::From_Names(&["alpha", "beta"]).Digest());
}

#[test]
fn Capability_Name_Uses_The_Prefix() {
	assert_eq!(
		Compositional::Cfg::Capability_Name("window"),
		"land_cap_window"
	);
}

#[test]
fn Capability_Flag_Derives_From_The_Capability_Name() {
	assert_eq!(Compositional::Cfg::Capability_Feature("Window"), "window");

	assert_eq!(
		Compositional::Cfg::Capability_Feature("CommandRelay"),
		"command_relay"
	);

	assert_eq!(
		Compositional::Cfg::Capability_Feature("DocumentService"),
		"document_service"
	);

	assert_eq!(
		Compositional::Cfg::Capability_Flag("Window"),
		"land_cap_window"
	);

	assert_eq!(
		Compositional::Cfg::Capability_Flag("CommandRelay"),
		"land_cap_command_relay"
	);

	assert_eq!(
		Compositional::Cfg::Capability_Flag("DocumentService"),
		"land_cap_document_service"
	);

	assert_eq!(
		Compositional::Cfg::Feature_From_Flag("land_cap_window"),
		"window"
	);

	assert_eq!(Compositional::Cfg::Feature_From_Flag("feature"), "feature");
}
