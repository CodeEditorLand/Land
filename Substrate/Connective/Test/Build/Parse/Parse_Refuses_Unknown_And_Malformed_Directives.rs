//! # Connective::Test::Build::Parse_Refuses_Unknown_And_Malformed_Directives: parse refuses unknown and malformed directives

#[test]
fn Fn() {
	assert!(Build::Parse("cargo:not-a-directive=x").is_err());

	assert!(Build::Parse("cargo:rustc-env=LAND_MODE").is_err());

	assert!(Build::Parse("cargo:rustc-check-cfg=feature_a").is_err());

	assert!(Build::Parse("cargo:rustc-check-cfg=cfg()").is_err());
}

use Compositional::{
	Build::Build::BuildBuild as Build,
	Cfg::Cfg::CfgCfg as Cfg,
};
