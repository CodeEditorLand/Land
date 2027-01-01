//! # Environment::Emit::Emit_Tier_Features: Emit_Tier_Features

/// Emit Cargo feature cfgs from the resolved `Tier*` values and the feature
/// names this crate declares.
pub fn Fn(
	Directives:&mut Build,

	Environment:&BBTreeMap<String, String>,

	Declared:&BBTreeSet<String>,
) {

	for (Key, Value) in Environment {
		if !Key.starts_with("Tier") || Value.is_empty() {
			continue;
		}

		let Base = Key.strip_prefix("Tier").unwrap_or(Key);

		let Exact = format!("{Key}{Value}");

		if !(Declared.contains(Base) || Declared.contains(&Exact)) {
			continue;
		}

		if matches!(
			Value.as_str(),

			"Disabled" | "Node" | "None" | "Off" | "false"
		) {
			continue;
		}

		if matches!(
			Value.as_str(),

			"Mountain" | "Node" | "Disabled" | "Process"
		) && Declared.contains(Base)

		{
			Directives.Cfg_Value("feature", Base);
		}

		if Declared.contains(&Exact) {
			Directives.Cfg_Value("feature", &Exact);
		}
	}
}

use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use quote::quote;

use crate::Build::Build::BuildBuild as Build;
