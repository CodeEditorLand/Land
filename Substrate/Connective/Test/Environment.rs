//! # Connective::Test::Environment: manifest version, prewarm rows and env
//! resolution
//!
//! ## Contract
//!
//! - `Environment::Manifest_Version(<Text>)` MUST return the `[package]`
//!   `version` value and MUST refuse missing versions or invalid TOML
//!   (mechanism: `Result`).
//! - `Prewarm_Rows(<Map>, <Discovered>)` MUST emit only discovered keys and the
//!   named prewarm keys, sorted; `Prewarm_Text` MUST contain a `pub const ALL`
//!   declaration.
//! - `Emit_Tier_Features(<Build>, <Map>, <Declared>)` MUST add a `feature` cfg
//!   line only for declared tiers that are enabled; an undeclared tier MUST add
//!   nothing.
//! - `Resolve_Map(<Root>, <Release>, <Probe>)` MUST read `.env.Land`, merge a
//!   `.env.Land.<Tier>` overlay, strip `export` and quotes, ignore comments,
//!   and MUST refuse `$` expansion (mechanism: `Result`).
//! - The strict resolver MUST return `Ok` for a valid temporary root and `Err`
//!   once an overlay contains a `$` reference.
//!
//! ## Limits
//!
//! - Uses a temporary directory under the system temp path and removes it at
//!   the end of the successful case; a failed assertion leaves it behind.
//! - Only the listed tier names and env files are covered; arbitrary `.env`
//!   syntax is not tested.
//!
//! Because: `.env.Land*` is the configuration boundary and `$` expansion is
//! deliberately refused rather than evaluated.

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

use std::{fs, path::PathBuf};

use Compositional::{Build::Build, Environment};

fn Temp_Root(Name:&str) -> PathBuf {
	let At = std::env::temp_dir()
		.join(format!("land-environment-test-{}-{Name}", std::process::id()));

	let _ = fs::remove_dir_all(&At);

	fs::create_dir_all(&At).expect("temp root");

	At
}

#[test]
fn Manifest_Version_Reads_Package_Version() {
	let Text = "[package]\nname = \"Mountain\"\nversion = \"1.2.3\"\n";

	assert_eq!(Environment::Manifest_Version(Text), Ok(String::from("1.2.3")));

	assert!(
		Environment::Manifest_Version("[package]\nname = \"Mountain\"\n")
			.is_err()
	);

	assert!(Environment::Manifest_Version("not toml").is_err());
}

#[test]
fn Prewarm_Rows_Include_Discovered_And_Named_Keys() {
	let mut Map = bbtree::unsync::BBTreeMap::new();

	Map.insert(String::from("Disable"), String::from("false"));

	Map.insert(String::from("TierIPC"), String::from("Mountain"));

	Map.insert(String::from("ProductNameLong"), String::from("FIDDEE"));

	Map.insert(String::from("Unrelated"), String::from("x"));

	let mut Discovered = bbtree::unsync::BBTreeSet::new();

	Discovered.insert(String::from("Disable"));

	let Rows = Environment::Prewarm_Rows(&Map, &Discovered);

	assert_eq!(
		Rows,
		vec![
			(String::from("Disable"), String::from("false")),
			(String::from("ProductNameLong"), String::from("FIDDEE")),
			(String::from("TierIPC"), String::from("Mountain")),
		]
	);

	let Text = Environment::Prewarm_Text(&Map, &Discovered);

	assert!(Text.contains("pub const ALL"));
}

#[test]
fn Emit_Tier_Features_Adds_Declared_Features_Only() {

	let mut Environment_Map = bbtree::unsync::BBTreeMap::new();

	Environment_Map
		.insert(String::from("TierTerminal"), String::from("Mountain"));

	Environment_Map
		.insert(String::from("TierTelemetry"), String::from("Disabled"));

	Environment_Map.insert(String::from("TierUnknown"), String::from("Node"));

	let mut Declared = bbtree::unsync::BBTreeSet::new();

	Declared.insert(String::from("Terminal"));

	Declared.insert(String::from("Telemetry"));

	let mut Directives = Build::New();

	Environment::Emit_Tier_Features(
		&mut Directives,

		&Environment_Map,

		&Declared,
	);

	assert_eq!(
		Directives.Cfg,

		vec![(String::from("feature"), Some(String::from("Terminal")))]
	);
}

#[test]
fn Resolve_Map_Strict_Merges_Overlays_And_Refuses_Expansion() {

	let Root = Temp_Root("strict");

	fs::write(
		Root.join(".env.Land"),

		"ProductNameLong=\"FIDDEE\"\n# comment\nexport Disable=false\n",
	)
	.expect("root env");

	fs::write(Root.join(".env.Land.Node"), "TierIPC=Node\n")
		.expect("node overlay");

	fs::write(
		Root.join(".env.Land.Production"),

		"ProductNameLong=\"RELEASE\"\n",
	)
	.expect("production root");

	let Resolved =
		Environment::Resolve_Map(&Root, false, |_| false).expect("resolve");

	assert_eq!(
		Resolved.get("ProductNameLong").map(String::as_str),

		Some("FIDDEE")
	);

	assert_eq!(Resolved.get("Disable").map(String::as_str), Some("false"));

	assert_eq!(Resolved.get("TierIPC").map(String::as_str), Some("Node"));

	let Release =
		Environment::Resolve_Map(&Root, true, |_| false).expect("release");

	assert_eq!(
		Release.get("ProductNameLong").map(String::as_str),

		Some("RELEASE")
	);

	fs::write(Root.join(".env.Land.Shim"), "ProductNameLong=$HOME\n")
		.expect("bad overlay");

	let Refused = Environment::Resolve_Map(&Root, false, |_| false);

	assert!(Refused.is_err());

	let _ = fs::remove_dir_all(&Root);
}
