//! # Environment::Resolve::Resolve_Files: Resolve_Files

use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use quote::quote;

use crate::Build::Build::Struct as Build;

use crate::Environment::Root::Domains::Const as Domains;
use crate::Environment::Resolve::Resolve::Fn as Resolve;
use crate::Environment::Resolve::Resolve_Map::Fn as Resolve_Map;
use crate::Environment::Resolve::Resolve_Files::Fn as Resolve_Files;
use crate::Environment::Resolve::Root_File::Fn as Root_File;
use crate::Environment::Resolve::Overlay_File::Fn as Overlay_File;
use crate::Environment::Resolve::Production_File::Fn as Production_File;
use crate::Environment::Parse::Apply_Strict::Fn as Apply_Strict;

/// The one file-order + strict-parse core both `Resolve` and `Resolve_Map`
/// use: root, production root, each domain overlay and its production sibling,
/// then the accepted caller variables last. `On_File` is called for every file
/// read so a build script can watch it.
pub(in crate::Environment) fn Fn<F:Fn(&str) -> bool, G:FnMut(&Path)>(
	LandRoot:&Path,

	Release:bool,

	Caller:F,

	On_File:&mut G,
) -> Result<(BBTreeMap<String, String>, BBTreeSet<String>), String> {
	let mut Resolved:BBTreeMap<String, String> = BBTreeMap::new();

	let mut Discovered:BBTreeSet<String> = BBTreeSet::new();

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

	for (Key, Value) in std::env::vars() {
		if Caller(&Key) {
			Resolved.insert(Key, Value);
		}
	}

	Ok((Resolved, Discovered))
}
