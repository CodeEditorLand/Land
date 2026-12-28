//! # LibraryStore::Test::ErrorProbe::error_enums_are_emitted_per_boundary: error enums are emitted per boundary
//!
//! ## Contract
//!
//! - `Fn` pins the `error_enums_are_emitted_per_boundary` case as authored.

#[test]
fn Fn() {

	let Errors = LibraryStore::Foundation::Error::Defaults();

	let Text = Emit::Error_Enums::Fn(&Errors).expect("emits error enums");

	for Boundary in [
		"Document",

		"IPC",

		"ExtensionHost",

		"Configuration",

		"Storage",

		"Route",

		"Lifecycle",

		"Terminal",
	] {
		assert!(
			Text.contains(&format!("pub enum {Boundary}")),

			"missing enum {Boundary}"
		);
	}

	assert!(Text.contains("SaveError"));

	assert!(Text.contains("E_DOC_SAVE"));

	// Deterministic: the same rows render the same bytes.
	let Again = Emit::Error_Enums::Fn(&Errors).expect("emits again");

	assert_eq!(Text, Again);
}

use LibraryStore::Build::Emit;
