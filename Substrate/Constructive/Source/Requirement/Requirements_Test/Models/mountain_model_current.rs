//! # Constructive::Requirement::Requirements_Test::mountain_model_current

#[test]
fn Fn() {
	let Root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");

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
use crate::Requirement::Declaration::Records::Fn as Records;
use crate::Requirement::Declaration::Table::Spec::Const as Spec;

use crate::Requirement::Requirements_Test::Support::StoreLock::Fn as Store_Lock;
use crate::Requirement::Requirements_Test::Support::Files::Fn as Files;
