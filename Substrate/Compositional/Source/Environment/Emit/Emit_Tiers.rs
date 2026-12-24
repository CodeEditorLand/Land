//! # Environment::Emit::Emit_Tiers: Emit_Tiers

/// Emit tier defaults, tier features and every `Tier*` value as
/// `cargo:rustc-env`.
pub fn Fn(
	Directives:&mut Build,

	Environment:&BBTreeMap<String, String>,

	Declared:&BBTreeSet<String>,
) {
	Emit_Tier_Defaults(Directives);

	Emit_Tier_Features(Directives, Environment, Declared);

	for (Key, Value) in Environment {
		if !Key.starts_with("Tier") {
			continue;
		}

		Directives.Set(Key, Value);

		Directives.Watch_Env(Key);
	}
}

use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use quote::quote;

use crate::Build::Build::Struct as Build;

use crate::Environment::Emit::Emit_Tier_Defaults::Fn as Emit_Tier_Defaults;
use crate::Environment::Emit::Emit_Tier_Features::Fn as Emit_Tier_Features;
