//! # Constructive::Requirement::Requirements_Test::shared_depends_on_no_element: no Substrate crate depends on an Element

#[test]
fn Fn() {
	let Root = TestSupport::Workspace::Root::Fn(env!("CARGO_MANIFEST_DIR"));

	let mut Manifests: Vec<std::path::PathBuf> = Vec::new();

	let Ok(Entries) = std::fs::read_dir(Root.join("Substrate")) else {
		return;
	};

	for Each in Entries.flatten() {
		let Manifest = Each.path().join("Cargo.toml");

		if Manifest.is_file() {
			Manifests.push(Manifest);
		}
	}

	let Bad: Vec<String> = Manifests
		.iter()
		.filter_map(|Path| {
			let Text = B!(std::fs::read_to_string(Path) |> Ok)?;

			if Text.contains("/Element/") || Text.contains("\"Element/") {
				Some(B!(Path |> Lossy))
			} else {
				None
			}
		})
		.collect();

	assert!(
		Bad.is_empty(),
		"Substrate crates depending on an Element: {Bad:?}"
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
