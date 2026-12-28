//! # LibraryStore::Test::Model::manifest_verify_names_leaks: manifest verify names leaks
//!
//! ## Contract
//!
//! - `Fn` pins the `manifest_verify_names_leaks` case as authored.

#[test]
fn Fn() {

	let Dir = Scratch("manifest-verify");

	let Capabilities = LibraryStore::Contract::Capability::Defaults();

	let Routes = LibraryStore::Contract::Route::Defaults();

	let Headless = LibraryStore::Contract::Composition::Defaults()
		.into_iter()
		.find(|Each| Each.ID == "Headless")
		.expect("Headless composition");

	let Manifest = LibraryStore::Build::Manifest::Derive::Fn(
		&Headless,

		&Capabilities,

		&Routes,
	);

	let mut Clean:String = String::new();

	for Item in &Manifest.Included {
		if let Some(Rest) = Item.strip_prefix("route:") {
			Clean.push_str(Rest.split('|').next().unwrap_or(""));

			Clean.push(' ');
		}
	}

	for Capability in &Capabilities {
		if Manifest
			.Included
			.iter()
			.any(|Each| *Each == format!("cap:{}", Capability.ID))

		{
			for Token in &Capability.Tokens {
				Clean.push_str(Token);

				Clean.push(' ');
			}
		}
	}

	std::fs::write(&Dir, Clean.as_bytes()).expect("writes probe");

	let Report = LibraryStore::Build::Manifest::Verify::Fn(
		&Manifest,

		&Capabilities,

		&Dir,
	)
	.expect("verifies");

	assert!(Report.Clean(), "clean binary must pass: {Report:?}");

	std::fs::write(&Dir, b"leaked sky://command/execute and CloseDocument")
		.expect("writes probe");

	let Report = LibraryStore::Build::Manifest::Verify::Fn(
		&Manifest,

		&Capabilities,

		&Dir,
	)
	.expect("verifies");

	assert!(!Report.Clean());

	assert!(
		Report
			.Forbidden_Hits
			.iter()
			.any(|Each| Each == "sky://command/execute")
	);

	assert!(Report.Forbidden_Hits.iter().any(|Each| Each == "CloseDocument"));

	let Desktop = LibraryStore::Contract::Composition::Defaults()
		.into_iter()
		.find(|Each| Each.ID == "Desktop+Sky")
		.expect("Desktop composition");

	let Manifest = LibraryStore::Build::Manifest::Derive::Fn(
		&Desktop,

		&Capabilities,

		&Routes,
	);

	std::fs::write(
		&Dir,

		b"binary with sky://command/execute and CloseDocument",
	)
	.expect("writes probe");

	let Report = LibraryStore::Build::Manifest::Verify::Fn(
		&Manifest,

		&Capabilities,

		&Dir,
	)
	.expect("verifies");

	assert!(
		Report.Forbidden_Hits.is_empty(),

		"Desktop must have no forbidden hits"
	);

	assert!(
		Report
			.Missing_Included
			.iter()
			.any(|Each| Each.contains("workbench.action.files.save")),

		"missing included routes must be named: {Report:?}"
	);
}

use std::path::Path;

use crate::Support::Shared::Scratch::Fn as Scratch;
