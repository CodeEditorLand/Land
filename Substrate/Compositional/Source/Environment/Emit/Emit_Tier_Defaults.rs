//! # Environment::Emit::Emit_Tier_Defaults: Emit_Tier_Defaults

use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use quote::quote;

use crate::Build::Build::Struct as Build;

use crate::Environment::Root::Land_Root::Fn as Land_Root;
use crate::Environment::Parse::Apply_Strict::Fn as Apply_Strict;

/// Emit compile-time defaults for every `Tier*` key declared in any
/// `.env.Land*` file at the Land root.
pub fn Fn(Directives:&mut Build) {
	let mut Defaults:BBTreeMap<String, String> = BBTreeMap::new();

	if let Some(Root) = Land_Root() {
		let mut Files:Vec<(String, PathBuf)> = std::fs::read_dir(&Root)
			.into_iter()
			.flatten()
			.flatten()
			.filter_map(|Entry| {
				let Name = Entry.file_name().to_string_lossy().to_string();

				Name.starts_with(".env.Land").then(|| (Name, Entry.path()))
			})
			.collect();

		Files.sort_by(|A, B| A.0.cmp(&B.0));

		for (_, At) in Files {
			let mut Parsed:BBTreeMap<String, String> = BBTreeMap::new();

			let mut Discovered:BBTreeSet<String> = BBTreeSet::new();

			if Apply_Strict(&mut Parsed, &mut Discovered, &At).is_err() {
				continue;
			}

			for (Key, Value) in Parsed {
				if Key.starts_with("Tier") && !Defaults.contains_key(&Key) {
					Defaults.insert(Key, Value);
				}
			}
		}
	}

	for (Key, Value) in Defaults {
		Directives.Set(&Key, &Value);
	}
}
