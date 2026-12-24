//! # Constructive::Requirement::Requirements_Test::mountain_rails_current

use std::path::{Path, PathBuf};
use Store::Build::Model;
use crate::Requirement::Declaration::Records::Fn as Records;
use crate::Requirement::Declaration::Table::Spec::Const as Spec;

use crate::Requirement::Requirements_Test::Support::StoreLock::Fn as Store_Lock;
use crate::Requirement::Requirements_Test::Support::Files::Fn as Files;

#[test]
fn Fn() {
	let Root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");

	let Knowledge = Root.join("Target/Knowledge.redb");

	if !Knowledge.is_file() {
		return;
	}

	let _Guard = B!(Locked(Store_Lock()));

	assert_eq!(
		B!(std::fs::read_to_string(&Root.join("Element/Mountain/Model/Rails.md")) |> Default),
		Store::Build::Model::Rails::Fn(
			"Mountain",
			"working-tree",
			&Store::Flow::Rail::Read(&Knowledge).expect("reads rails")
		),
		"Element/Mountain/Model/Rails.md is stale: re-run `Store project \
		 <store> Mountain Element/Mountain`"
	);
}
