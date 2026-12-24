//! # Constructive::Requirement::Requirements_Test::mountain_capabilities_current

#[test]
fn Fn() {
	let Root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");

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
use crate::Requirement::Declaration::Records::Fn as Records;
use crate::Requirement::Declaration::Table::Spec::Const as Spec;

use crate::Requirement::Requirements_Test::Support::StoreLock::Fn as Store_Lock;
use crate::Requirement::Requirements_Test::Support::Files::Fn as Files;
