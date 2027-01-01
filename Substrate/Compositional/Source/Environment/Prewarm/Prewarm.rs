//! # Environment::Prewarm::Prewarm: Prewarm

/// Emit every prewarm row as a build directive and return the generated
/// `Environment.rs` text for the caller to write into `OUT_DIR`.
pub fn Fn(
	Directives: &mut Build,

	Environment: &BBTreeMap<String, String>,

	Discovered: &BBTreeSet<String>,
) -> String {
	for (Key, Value) in Prewarm_Rows(Environment, Discovered) {
		Directives.Set(&Key, &Value);

		Directives.Watch_Env(&Key);
	}

	Prewarm_Text(Environment, Discovered)
}

use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use quote::quote;

use crate::{
	Build::Build::BuildBuild as Build,
	Environment::Prewarm::{
		Prewarm_Rows::Fn as Prewarm_Rows,
		Prewarm_Text::Fn as Prewarm_Text,
	},
};
