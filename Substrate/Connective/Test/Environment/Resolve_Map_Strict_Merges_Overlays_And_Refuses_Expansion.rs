//! # Connective::Test::Environment::Resolve_Map_Strict_Merges_Overlays_And_Refuses_Expansion: resolve map strict merges overlays and refuses expansion

#[test]
fn Fn() {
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

	let Resolved = Resolve_Map(&Root, false, |_| false).expect("resolve");

	assert_eq!(
		Resolved.get("ProductNameLong").map(String::as_str),
		Some("FIDDEE")
	);

	assert_eq!(Resolved.get("Disable").map(String::as_str), Some("false"));

	assert_eq!(Resolved.get("TierIPC").map(String::as_str), Some("Node"));

	assert_eq!(
		Resolve_Map(&Root, true, |_| false)
			.expect("release")
			.get("ProductNameLong")
			.map(String::as_str),
		Some("RELEASE")
	);

	fs::write(Root.join(".env.Land.Shim"), "ProductNameLong=$HOME\n")
		.expect("bad overlay");

	assert!(Resolve_Map(&Root, false, |_| false).is_err());

	let _ = fs::remove_dir_all(&Root);
}

use std::{fs, path::PathBuf};

use Compositional::{
	Build::Build::BuildBuild as Build,
	Environment::{
		Emit::Emit_Tier_Features::Fn as Emit_Tier_Features,
		Manifest::Manifest_Version::Fn as Manifest_Version,
		Prewarm::{
			Prewarm_Rows::Fn as Prewarm_Rows,
			Prewarm_Text::Fn as Prewarm_Text,
		},
		Resolve::Resolve_Map::Fn as Resolve_Map,
	},
};

use crate::Support::TempRoot::Fn as Temp_Root;
