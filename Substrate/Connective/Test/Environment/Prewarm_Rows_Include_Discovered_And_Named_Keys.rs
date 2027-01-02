//! # Connective::Test::Environment::Prewarm_Rows_Include_Discovered_And_Named_Keys: prewarm rows include discovered and named keys

#[test]
fn Fn() {
	let mut Map = bbtree::unsync::BBTreeMap::new();

	Map.insert(String::from("Disable"), String::from("false"));

	Map.insert(String::from("TierIPC"), String::from("Mountain"));

	Map.insert(String::from("ProductNameLong"), String::from("FIDDEE"));

	Map.insert(String::from("Unrelated"), String::from("x"));

	let mut Discovered = bbtree::unsync::BBTreeSet::new();

	Discovered.insert(String::from("Disable"));

	assert_eq!(
		Prewarm_Rows(&Map, &Discovered),
		vec![
			(String::from("Disable"), String::from("false")),
			(String::from("ProductNameLong"), String::from("FIDDEE")),
			(String::from("TierIPC"), String::from("Mountain")),
		]
	);

	assert!(Prewarm_Text(&Map, &Discovered).contains("pub const ALL"));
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
