//! # Constructive::Requirement::Requirements_Test::wind_services_current: the Wind services projection matches the store's service rows

#[test]
fn Fn() {
	let Root = TestSupport::Workspace::Root::Fn(env!("CARGO_MANIFEST_DIR"));

	let Knowledge = Root.join("Target/Knowledge.redb");

	if !Knowledge.is_file() {
		return;
	}

	let _Guard = B!(Locked(Store_Lock()));

	assert_eq!(
		B!(std::fs::read_to_string(&Root.join("Element/Wind/Model/Services.md")) |> Default),
		Store::Build::Model::Services::Fn(
			"Wind",
			"working-tree",
			&Store::Contract::Service::Read(&Knowledge)
				.expect("reads services")
		),
		"Element/Wind/Model/Services.md is stale: re-run `Store project \
		 <store> Wind Element/Wind`"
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
