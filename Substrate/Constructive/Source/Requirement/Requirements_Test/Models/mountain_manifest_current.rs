//! # Constructive::Requirement::Requirements_Test::mountain_manifest_current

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

	let Capabilities =
		Store::Contract::Capability::Read(&Knowledge).expect("reads capabilities");

	let Compositions =
		Store::Contract::Composition::Read(&Knowledge).expect("reads compositions");

	let Routes = Store::Contract::Route::Read(&Knowledge).expect("reads routes");

	let Active =
		Store::Contract::Selection::Active::Fn(&Knowledge).expect("active selection");

	let Composition = Compositions
		.iter()
		.find(|Each| Each.ID == Active.Composition)
		.expect("active composition exists");

	let (Rails, _) = Store::Flow::Rail::Reduce::Fn(
		&Capabilities,
		&Compositions,
		&Routes,
		&Composition.ID,
		&[],
	)
	.expect("reduces rails");

	assert_eq!(
		B!(std::fs::read_to_string(&Root.join("Element/Mountain/Model/Manifest.md")) |> Default),
		Store::Build::Model::Manifests::Fn(
			"Mountain",
			"working-tree",
			&[Store::Build::Manifest::Derive_From_Rails::Fn(
				Composition,
				&Rails,
				&Capabilities,
				&Routes,
			)]
		),
		"Element/Mountain/Model/Manifest.md is stale: re-run `Store \
		 project <store> Mountain Element/Mountain`"
	);
}
