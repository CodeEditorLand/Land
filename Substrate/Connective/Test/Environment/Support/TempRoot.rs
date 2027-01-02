//! # Connective::Test::Environment::Support::TempRoot: a scratch directory under `land-environment-test` for environment tests

pub fn Fn(Name: &str) -> PathBuf {
	TestSupport::Scratch::Dir::Fn("land-environment-test", Name)
}

use std::path::PathBuf;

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
