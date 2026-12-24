//! # Environment::Root::Land_Root: Land_Root

use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use quote::quote;

use crate::Build::Build::Struct as Build;



/// Discover the Land root: the first ancestor of `CARGO_MANIFEST_DIR` that
/// holds `.env.Land` or `.env.Land.Sample`.
pub fn Fn() -> Option<PathBuf> {
	let Manifest = std::env::var("CARGO_MANIFEST_DIR").ok()?;

	for Base in PathBuf::from(Manifest).ancestors().take(5) {
		if Base.join(".env.Land").is_file()
			|| Base.join(".env.Land.Sample").is_file()
		{
			return Some(Base.to_path_buf());
		}
	}

	None
}
