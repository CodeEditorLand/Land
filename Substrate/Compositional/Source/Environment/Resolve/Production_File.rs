//! # Environment::Resolve::Production_File: Production_File

pub(in crate::Environment) fn Fn(
	LandRoot:&Path,

	Suffix:&str,
) -> Option<PathBuf> {

	let At = LandRoot.join(format!(".env.Land.Production{Suffix}"));

	match At.is_file() {
		true => Some(At),

		false => None,
	}
}

use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use quote::quote;

use crate::Build::Build::BuildBuild as Build;
