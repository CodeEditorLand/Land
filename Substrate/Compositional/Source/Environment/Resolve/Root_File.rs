//! # Environment::Resolve::Root_File: Root_File

pub(in crate::Environment) fn Fn(LandRoot:&Path) -> Option<PathBuf> {

	for Name in Root_Files {
		let At = LandRoot.join(Name);

		if At.is_file() {
			return Some(At);
		}
	}

	None
}

use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use quote::quote;

use crate::{
	Build::Build::BuildBuild as Build,
	Environment::Root::Root_Files::Const as Root_Files,
};
