//! # Connective::Test::Environment::Manifest_Version_Reads_Package_Version: manifest version reads package version

#[test]
fn Fn() {
	assert_eq!(
		Manifest_Version(
			"[package]\nname = \"Mountain\"\nversion = \"1.2.3\"\n"
		),
		Ok(String::from("1.2.3"))
	);

	assert!(Manifest_Version("[package]\nname = \"Mountain\"\n").is_err());

	assert!(Manifest_Version("not toml").is_err());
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
