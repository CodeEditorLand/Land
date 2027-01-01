//! # Environment::Manifest::Package_Boilerplate: Package_Boilerplate

/// Watch `Cargo.toml`, emit `CARGO_PKG_VERSION` from its version and return
/// that version.
pub fn Fn(Directives:&mut Build) -> Result<String, String> {

	Directives.Watch_Existing("Cargo.toml");

	let Text = std::fs::read_to_string("Cargo.toml")
		.map_err(|Why| format!("Cargo.toml cannot be read: {Why}"))?;

	let Version = Manifest_Version(&Text)?;

	Directives.Set("CARGO_PKG_VERSION", &Version);

	Ok(Version)
}

use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use quote::quote;

use crate::{
	Build::Build::BuildBuild as Build,
	Environment::Manifest::Manifest_Version::Fn as Manifest_Version,
};
