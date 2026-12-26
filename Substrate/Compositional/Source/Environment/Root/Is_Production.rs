//! # Environment::Root::Is_Production: Is_Production

/// Whether this run is a production build.
pub fn Fn() -> bool {

	let Node = std::env::var("NODE_ENV").unwrap_or_default();

	let Profile = std::env::var("Profile").unwrap_or_default();

	Node == "production"
		|| Profile.contains("release")

		|| Profile.contains("Release")
}

use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use quote::quote;

use crate::Build::Build::Struct as Build;
