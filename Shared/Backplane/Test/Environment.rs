//! Tests for `Backplane::Environment`.
//!
//! Covers the pure parsing/rendering helpers and the strict `.env.Land*`
//! resolver against a temporary Land root.

use std::fs;
use std::path::PathBuf;

use Backplane::Build::Build;
use Backplane::Environment;

fn Temp_Root(Name:&str) -> PathBuf {
	let At = std::env::temp_dir().join(format!(
		"land-environment-test-{}-{Name}",
		std::process::id()
	));

	let _ = fs::remove_dir_all(&At);

	fs::create_dir_all(&At).expect("temp root");

	At
}

#[test]
fn Unquote_Strips_Quotes_And_Trailing_Comments() {
	assert_eq!(Environment::Unquote("\"value\""), "value");

	assert_eq!(Environment::Unquote("'value'"), "value");

	assert_eq!(Environment::Unquote("value # comment"), "value");

	assert_eq!(Environment::Unquote(" value "), "value");
}

#[test]
fn Manifest_Version_Reads_Package_Version() {
	let Text = "[package]\nname = \"Mountain\"\nversion = \"1.2.3\"\n";

	assert_eq!(
		Environment::Manifest_Version(Text),
		Ok(String::from("1.2.3"))
	);

	assert!(Environment::Manifest_Version("[package]\nname = \"Mountain\"\n").is_err());

	assert!(Environment::Manifest_Version("not toml").is_err());
}

#[test]
fn Prewarm_Rows_Include_Discovered_And_Named_Keys() {
	let mut Map = std::collections::BTreeMap::new();

	Map.insert(String::from("Disable"), String::from("false"));

	Map.insert(String::from("TierIPC"), String::from("Mountain"));

	Map.insert(String::from("ProductNameLong"), String::from("FIDDEE"));

	Map.insert(String::from("Unrelated"), String::from("x"));

	let mut Discovered = std::collections::BTreeSet::new();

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
	let mut Environment_Map = std::collections::BTreeMap::new();

	Environment_Map.insert(String::from("TierTerminal"), String::from("Node"));

	Environment_Map.insert(String::from("TierTelemetry"), String::from("Disabled"));

	Environment_Map.insert(String::from("TierUnknown"), String::from("Node"));

	let mut Declared = std::collections::BTreeSet::new();

	Declared.insert(String::from("Terminal"));

	Declared.insert(String::from("Telemetry"));

	let mut Directives = Build::New();

	Environment::Emit_Tier_Features(&mut Directives, &Environment_Map, &Declared);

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

	fs::write(
		Root.join(".env.Land.Node"),
		"TierIPC=Node\n",
	)
	.expect("node overlay");

	fs::write(
		Root.join(".env.Land.Production"),
		"ProductNameLong=\"RELEASE\"\n",
	)
	.expect("production root");

	let Resolved = Environment::Resolve_Map(&Root, false, |_| false).expect("resolve");

	assert_eq!(
		Resolved.get("ProductNameLong").map(String::as_str),
		Some("FIDDEE")
	);

	assert_eq!(Resolved.get("Disable").map(String::as_str), Some("false"));

	assert_eq!(Resolved.get("TierIPC").map(String::as_str), Some("Node"));

	let Release = Environment::Resolve_Map(&Root, true, |_| false).expect("release");

	assert_eq!(
		Release.get("ProductNameLong").map(String::as_str),
		Some("RELEASE")
	);

	fs::write(
		Root.join(".env.Land.Shim"),
		"ProductNameLong=$HOME\n",
	)
	.expect("bad overlay");

	let Refused = Environment::Resolve_Map(&Root, false, |_| false);

	assert!(Refused.is_err());

	let _ = fs::remove_dir_all(&Root);
}
