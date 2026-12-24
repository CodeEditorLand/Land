//! # Constructive::Requirement::Requirements_Test::mountain_editor_plan_comes_from_store

use std::path::{Path, PathBuf};
use Store::Build::Model;
use crate::Requirement::Declaration::Records::Fn as Records;
use crate::Requirement::Declaration::Table::Spec::Const as Spec;

use crate::Requirement::Requirements_Test::Support::StoreLock::Fn as Store_Lock;
use crate::Requirement::Requirements_Test::Support::Files::Fn as Files;

#[test]
fn Fn() {
	let Root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");

	assert!(
		!B!(std::fs::read_to_string(Root.join(
		"Element/Mountain/Configuration/Build.rs"
	)) |> Default)
		.contains("Editor.json"),
		"Mountain/Build.rs must read the Editor plan from Knowledge.redb, \
		 not Plan/Editor.json"
	);

	assert!(
		!Root.join("Element/Mountain/Plan/Editor.json").exists(),
		"Element/Mountain/Plan/Editor.json must be deleted (the plan \
		 lives in redb)"
	);
}
