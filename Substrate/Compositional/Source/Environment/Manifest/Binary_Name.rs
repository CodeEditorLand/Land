//! # Environment::Manifest::Binary_Name: Binary_Name

/// The binary name a crate builds, read from its own `Cargo.toml`
/// (`[[bin]] name`, falling back to `[package] name`).
pub fn Fn(Manifest:&Path) -> Option<String> {

	let Text = std::fs::read_to_string(Manifest).ok()?;

	let Value = toml::from_str::<toml::Value>(&Text).ok()?;

	Value
		.get("bin")
		.and_then(|Each| Each.as_array())
		.and_then(|List| List.first())
		.and_then(|Each| Each.get("name"))
		.and_then(|Each| Each.as_str())
		.map(|Each| Each.to_string())
		.or_else(|| {
			Value
				.get("package")
				.and_then(|Each| Each.get("name"))
				.and_then(|Each| Each.as_str())
				.map(|Each| Each.to_string())
		})
}

use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use quote::quote;

use crate::Build::Build::BuildBuild as Build;
