//! # Environment::Resolve::Resolve_Map: Resolve_Map

/// Resolve the `.env.Land*` files under `LandRoot` with the strict shell-like
/// parser: `$`/backticks outside single quotes and malformed lines are refused
/// with `file:line`, and caller variables win only when `Caller` accepts them.
pub fn Fn<F:Fn(&str) -> bool>(
	LandRoot:&Path,

	Release:bool,

	Caller:F,
) -> Result<BBTreeMap<String, String>, String> {
	let mut Ignore = |_:&Path| {};

	Resolve_Files(LandRoot, Release, Caller, &mut Ignore).map(|(Map, _)| Map)
}

use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use quote::quote;

use crate::Build::Build::Struct as Build;

use crate::Environment::Resolve::Resolve::Fn as Resolve;
use crate::Environment::Resolve::Resolve_Map::Fn as Resolve_Map;
use crate::Environment::Resolve::Resolve_Files::Fn as Resolve_Files;
