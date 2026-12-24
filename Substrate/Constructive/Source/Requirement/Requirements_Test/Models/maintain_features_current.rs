//! # Constructive::Requirement::Requirements_Test::maintain_features_current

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
		B!(std::fs::read_to_string(&Root.join("Element/Maintain/Model/Features.md")) |> Default),
		Store::Build::Model::Features::Fn(
			"Maintain",
			"working-tree",
			&Store::Contract::Feature::Read(&Knowledge).expect("reads features")
		),
		"Element/Maintain/Model/Features.md is stale: re-run `Store \
		 project <store> Maintain Element/Maintain`"
	);
}
