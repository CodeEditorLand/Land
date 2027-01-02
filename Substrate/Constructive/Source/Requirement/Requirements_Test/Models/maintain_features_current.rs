//! # Constructive::Requirement::Requirements_Test::maintain_features_current: the Maintain features projection matches the store's feature rows

#[test]
fn Fn() {
	let Root = TestSupport::Workspace::Root::Fn(env!("CARGO_MANIFEST_DIR"));

	let Knowledge = Root.join("Target/Knowledge.redb");

	if !Knowledge.is_file() {
		return;
	}

	let _Guard = B!(Locked(Store_Lock()));

	assert_eq!(
		B!(std::fs::read_to_string(&Root.join("Element/Maintain/Model/Features.md")) |> Default),
		Store::Build::Model::Features::Fn(
			"Maintain",
			"working-tree",
			&Store::Contract::Feature::Read(&Knowledge)
				.expect("reads features")
		),
		"Element/Maintain/Model/Features.md is stale: re-run `Store \
		 project <store> Maintain Element/Maintain`"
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
