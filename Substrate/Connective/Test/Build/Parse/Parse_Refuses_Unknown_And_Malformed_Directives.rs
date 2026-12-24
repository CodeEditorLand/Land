//! # Connective::Test::Build::Parse_Refuses_Unknown_And_Malformed_Directives

#[test]
fn Fn() {
	assert!(Build::Parse("cargo:not-a-directive=x").is_err());

	assert!(Build::Parse("cargo:rustc-env=LAND_MODE").is_err());

	assert!(Build::Parse("cargo:rustc-check-cfg=feature_a").is_err());

	assert!(Build::Parse("cargo:rustc-check-cfg=cfg()").is_err());
}

use Compositional::{
	Build::Build::Struct as Build,
	Cfg::Cfg::Struct as Cfg,
};
