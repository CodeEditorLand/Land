//! # Environment::Resolve::Resolve_Files: Resolve_Files

/// The one file-order + strict-parse core both `Resolve` and `Resolve_Map`
/// use: root, production root, each domain overlay and its production sibling,
/// then the accepted caller variables last. `On_File` is called for every file
/// read so a build script can watch it.
pub(in crate::Environment) fn Fn<F: Fn(&str) -> bool, G: FnMut(&Path)>(
	LandRoot: &Path,

	Release: bool,

	Caller: F,

	On_File: &mut G,
) -> Result<(BBTreeMap<String, String>, BBTreeSet<String>), String> {
	let mut Resolved: BBTreeMap<String, String> = BBTreeMap::new();

	let mut Discovered: BBTreeSet<String> = BBTreeSet::new();

	if let Some(At) = Root_File(LandRoot) {
		On_File(&At);

		Apply_Strict(&mut Resolved, &mut Discovered, &At)?;
	}

	if Release {
		if let Some(At) = Production_File(LandRoot, "") {
			On_File(&At);

			Apply_Strict(&mut Resolved, &mut Discovered, &At)?;
		}
	}

	for Domain in Domains {
		if let Some(At) = Overlay_File(LandRoot, Domain) {
			On_File(&At);

			Apply_Strict(&mut Resolved, &mut Discovered, &At)?;
		}

		if Release {
			if let Some(At) = Production_File(LandRoot, Domain) {
				On_File(&At);

				Apply_Strict(&mut Resolved, &mut Discovered, &At)?;
			}
		}
	}

	for (Key, Value) in Hosted::Environment::Read::Vars() {
		if Caller(&Key) {
			Resolved.insert(Key, Value);
		}
	}

	Ok((Resolved, Discovered))
}

use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use quote::quote;

use crate::{
	Build::Build::BuildBuild as Build,
	Environment::{
		Parse::Apply_Strict::Fn as Apply_Strict,
		Resolve::{
			Overlay_File::Fn as Overlay_File,
			Production_File::Fn as Production_File,
			Resolve::Fn as Resolve,
			Resolve_Files::Fn as Resolve_Files,
			Resolve_Map::Fn as Resolve_Map,
			Root_File::Fn as Root_File,
		},
		Root::Domains::Const as Domains,
	},
};
