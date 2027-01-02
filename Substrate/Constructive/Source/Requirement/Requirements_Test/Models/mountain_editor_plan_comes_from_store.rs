//! # Constructive::Requirement::Requirements_Test::mountain_editor_plan_comes_from_store: the Mountain editor plan comes from the store, not a checked-in JSON plan

#[test]
fn Fn() {
	let Root = TestSupport::Workspace::Root::Fn(env!("CARGO_MANIFEST_DIR"));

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

use std::path::{Path, PathBuf};

use Store::Build::Model;

use crate::Requirement::{
	Declaration::{Records::Fn as Records, Table::Spec::Const as Spec},
	Requirements_Test::Support::{
		Files::Fn as Files,
		StoreLock::Fn as Store_Lock,
	},
};
