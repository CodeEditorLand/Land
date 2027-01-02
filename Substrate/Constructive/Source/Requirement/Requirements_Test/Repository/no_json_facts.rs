//! # Constructive::Requirement::Requirements_Test::no_json_facts: no JSON fact files live under the model, fact, plan or substrate paths

#[test]
fn Fn() {
	let Root = Path::new(env!("CARGO_MANIFEST_DIR"))
		.join("../..")
		.canonicalize()
		.unwrap_or_else(|_| {
			TestSupport::Workspace::Root::Fn(env!("CARGO_MANIFEST_DIR"))
		});

	let mut All: Vec<std::path::PathBuf> = Vec::new();

	for Base in ["Substrate", "Element"] {
		Files(&Root.join(Base), &mut All);
	}

	let Bad: Vec<String> = All
		.iter()
		.filter(|Path| B!(Extension(Path)) == Some("json"))
		.map(|Path| Hosted::Path::Slash::Fn(&B!(Path |> Lossy)))
		.filter(|Text| {
			Text.contains("/Model/")
				|| Text.contains("/Store/Facts/")
				|| Text.contains("/Substrate/")
				|| Text.contains("/Plan/")
		})
		.collect();

	assert!(Bad.is_empty(), "JSON fact files present: {Bad:?}");
}

use std::path::{Path, PathBuf};

use Store::Build::Model;

use crate::Requirement::{
	Declaration::{Records::Fn as Records, Table::Spec::Const as Spec},
	Requirements_Test::Support::{
		Files::Fn as Files,
		StoreLock::Fn as Store_Lock,
	},
};
