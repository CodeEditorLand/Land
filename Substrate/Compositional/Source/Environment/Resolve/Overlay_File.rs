//! # Environment::Resolve::Overlay_File: Overlay_File

pub(in crate::Environment) fn Fn(
	LandRoot:&Path,

	Suffix:&str,
) -> Option<PathBuf> {

	let Base = format!(".env.Land{Suffix}");

	for Name in [Base.clone(), format!("{Base}.Sample")] {
		let At = LandRoot.join(&Name);

		if At.is_file() {
			return Some(At);
		}
	}

	None
}

use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use quote::quote;

use crate::Build::Build::BuildBuild as Build;
