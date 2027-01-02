//! # Constructive::Requirement::Requirements_Test::mountain_capabilities_current: the Mountain capabilities projection matches the store's capability rows

#[test]
fn Fn() {
	let Root = TestSupport::Workspace::Root::Fn(env!("CARGO_MANIFEST_DIR"));

	let Knowledge = Root.join("Target/Knowledge.redb");

	if !Knowledge.is_file() {
		return;
	}

	let _Guard = B!(Locked(Store_Lock()));

	assert_eq!(
		B!(std::fs::read_to_string(&Root.join("Element/Mountain/Model/Capabilities.md")) |> Default),
		Store::Build::Model::Capabilities::Fn(
			"Mountain",
			"working-tree",
			&Store::Contract::Capability::Read(&Knowledge)
				.expect("reads capabilities")
		),
		"Element/Mountain/Model/Capabilities.md is stale: re-run `Store \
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
