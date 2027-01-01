//! # Environment::Manifest::Declared_Features: Declared_Features

/// The feature names a crate declares in its own `Cargo.toml`.
pub fn Fn(Manifest:&Path) -> BBTreeSet<String> {

	let Ok(Text) = std::fs::read_to_string(Manifest) else {
		return BBTreeSet::new();
	};

	let Ok(Value) = toml::from_str::<toml::Value>(&Text) else {
		return BBTreeSet::new();
	};

	Value
		.get("features")
		.and_then(|Each| Each.as_table())
		.map(|Table| Table.keys().cloned().collect())
		.unwrap_or_default()
}

use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use quote::quote;

use crate::Build::Build::BuildBuild as Build;
