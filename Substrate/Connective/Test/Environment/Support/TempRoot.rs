//! # Connective::Test::Environment::Support::TempRoot

pub fn Fn(Name:&str) -> PathBuf {

	let At = std::env::temp_dir()
		.join(format!("land-environment-test-{}-{Name}", std::process::id()));

	let _ = fs::remove_dir_all(&At);

	fs::create_dir_all(&At).expect("temp root");

	At
}

use std::{fs, path::PathBuf};

use Compositional::{
	Build::Build::Struct as Build,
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
