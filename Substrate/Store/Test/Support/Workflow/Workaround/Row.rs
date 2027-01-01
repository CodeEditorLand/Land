//! # LibraryStore::Test::Support::Workflow::Workaround::Row: Row fixture
//!
//! ## Contract
//!
//! - `Fn` provides the `Row` fixture.

pub fn Fn() -> Type {
	Type {
		Cause: String::from("Obligation/Extension::Shared"),

		Derivation: String::from("test"),

		Element: String::from("Rest"),

		Evidence: String::from("marker:typescript-runtime"),

		ID: String::from("Rest/Example"),

		Kind: String::from("Workaround"),

		Mechanism: String::from("substitute"),

		Regime: vec![String::from("TierIPC=Node")],

		Retire: String::from(
			"derive the runtime requirement from the manifest",
		),

		Status: String::from("Open"),

		Target: String::from("extensions/node_modules/typescript"),

		Witness: String::from("Rest/Test/Extension::Runtime_Entry_Exists"),
	}
}

use std::path::Path;

use LibraryStore::Workflow::Workaround::{Type, Validate};
