//! # Constructive::Requirement::Requirements_Test::wind_model_current: the Wind channels projection matches the store's channel rows

#[test]
fn Fn() {
	let Root = TestSupport::Workspace::Root::Fn(env!("CARGO_MANIFEST_DIR"));

	let Knowledge = Root.join("Target/Knowledge.redb");

	if !Knowledge.is_file() {
		return;
	}

	let _Guard = B!(Locked(Store_Lock()));

	assert_eq!(
		B!(std::fs::read_to_string(&Root.join("Element/Wind/Model/Channels.md")) |> Default),
		Store::Build::Model::Channels::Fn(
			"Wind",
			"working-tree",
			&Store::Contract::Channel::Read(&Knowledge)
				.expect("reads channels")
		),
		"Element/Wind/Model/Channels.md is stale: re-run `Store project \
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
