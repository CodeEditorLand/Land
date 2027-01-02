//! # Connective::Test::Environment::Emit_Tier_Features_Adds_Declared_Features_Only: emit tier features adds declared features only

#[test]
fn Fn() {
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

	Emit_Tier_Features(&mut Directives, &Environment_Map, &Declared);

	assert_eq!(
		Directives.Cfg,
		vec![(String::from("feature"), Some(String::from("Terminal")))]
	);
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
