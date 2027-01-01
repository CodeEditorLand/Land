//! # Environment::Parse::Apply_Strict: Apply_Strict

pub(in crate::Environment) fn Fn(
	Resolved: &mut BBTreeMap<String, String>,

	Discovered: &mut BBTreeSet<String>,

	At: &Path,
) -> Result<(), String> {
	let Text = std::fs::read_to_string(At)
		.map_err(|Cause| format!("{}: {Cause}", At.display()))?;

	for (Index, Raw) in Text.lines().enumerate() {
		Parse_Line_Strict(Resolved, Discovered, At, Index + 1, Raw)?;
	}

	Ok(())
}

use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use quote::quote;

use crate::{
	Build::Build::BuildBuild as Build,
	Environment::Parse::Parse_Line_Strict::Fn as Parse_Line_Strict,
};
