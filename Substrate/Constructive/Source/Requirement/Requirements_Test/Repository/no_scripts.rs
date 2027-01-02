//! # Constructive::Requirement::Requirements_Test::no_scripts: no script helpers live outside test folders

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
		.filter(|Path| {
			!Hosted::Path::Slash::Fn(&B!(Path |> Lossy)).contains("/Test/")
		})
		.filter(|Path| matches!(B!(Extension(Path)), Some("py") | Some("mjs")))
		.map(|Path| Hosted::Path::Slash::Fn(&B!(Path |> Lossy)))
		.collect();

	assert!(Bad.is_empty(), "script helpers present: {Bad:?}");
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
