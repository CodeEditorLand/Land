//! # Environment::Prewarm::Prewarm_Rows: Prewarm_Rows

/// The rows pre-warmed into `cargo:rustc-env` and the generated module.
pub fn Fn(
	Environment:&BBTreeMap<String, String>,

	Discovered:&BBTreeSet<String>,
) -> Vec<(String, String)> {

	let mut Rows:Vec<(String, String)> = Vec::new();

	for Key in Discovered {
		if let Some(Value) = Environment.get(Key) {
			Rows.push((Key.clone(), Value.clone()));
		}
	}

	for (Key, Value) in Environment {
		if (Key.starts_with("Tier")
			|| Key.starts_with("Product")
			|| Key.starts_with("Network"))

			&& !Discovered.contains(Key)

		{
			Rows.push((Key.clone(), Value.clone()));
		}
	}

	Rows.sort();

	Rows
}

use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use quote::quote;

use crate::Build::Build::Struct as Build;
