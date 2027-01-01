//! # Environment::Resolve::Resolve: Resolve

/// Discover and merge every `.env.Land*` input with the strict parser,
/// watching every file read and every `.env.Land*` overlay in the root.
pub fn Fn(
	Directives: &mut Build,
) -> Result<(BBTreeMap<String, String>, BBTreeSet<String>), String> {
	let Some(Root) = Land_Root() else {
		return Ok((
			Hosted::Environment::Read::Vars().into_iter().collect(),
			BBTreeSet::new(),
		));
	};

	let mut Watched = |At: &Path| {
		Directives.Watch_Existing(&At.display().to_string());
	};

	let (Resolved, Discovered) =
		Resolve_Files(&Root, Is_Production(), |_| true, &mut Watched)?;

	// Every other `.env.Land*` file is an optional overlay; editing it
	// invalidates the build script. The listing is sorted by name so the
	// directives are the same on every filesystem.
	let mut Overlays: Vec<(String, PathBuf)> = std::fs::read_dir(&Root)
		.into_iter()
		.flatten()
		.flatten()
		.filter_map(|Entry| {
			let Name = Entry.file_name().to_string_lossy().to_string();

			Name.starts_with(".env.Land").then(|| (Name, Entry.path()))
		})
		.collect();

	Overlays.sort_by(|A, B| A.0.cmp(&B.0));

	for (_, At) in Overlays {
		Directives.Watch_Existing(&At.display().to_string());
	}

	Ok((Resolved, Discovered))
}

use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use quote::quote;

use crate::{
	Build::Build::BuildBuild as Build,
	Environment::{
		Resolve::Resolve_Files::Fn as Resolve_Files,
		Root::{
			Is_Production::Fn as Is_Production,
			Land_Root::Fn as Land_Root,
		},
	},
};
