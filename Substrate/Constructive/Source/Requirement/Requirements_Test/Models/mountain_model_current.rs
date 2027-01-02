//! # Constructive::Requirement::Requirements_Test::mountain_model_current: the Mountain commands projection matches the store's route rows

#[test]
fn Fn() {
	let Root = TestSupport::Workspace::Root::Fn(env!("CARGO_MANIFEST_DIR"));

	let Knowledge = Root.join("Target/Knowledge.redb");

	if !Knowledge.is_file() {
		return;
	}

	let _Guard = B!(Locked(Store_Lock()));

	assert_eq!(
		B!(std::fs::read_to_string(&Root.join("Element/Mountain/Model/Commands.md")) |> Default),
		Store::Build::Model::Routes::Fn(
			"Mountain",
			"working-tree",
			&Store::Contract::Route::Read(&Knowledge).expect("reads routes")
		),
		"Element/Mountain/Model/Commands.md is stale: re-run `Store \
		 project <store> Mountain Element/Mountain`"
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
