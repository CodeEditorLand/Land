//! # LibraryStore::Test::HostOverride::A_Complete_Override_And_Substitution_Validate: A Complete Override And Substitution Validate
//!
//! ## Contract
//!
//! - `Fn` pins the `A_Complete_Override_And_Substitution_Validate` case as
//!   authored.

#[test]
fn Fn() {

	assert!(
		Host::Dispersion::Override::Validate(
			Path::new(""),

			&Override_Row("Tauri/Clipboard/macOS", "Clipboard", 10, "")
		)
		.is_ok()
	);

	assert!(
		Host::Dispersion::Substitution::Validate(
			Path::new(""),

			&Sub_Row("Tauri-to-GPUI", "Tauri", "GPUI", "Active")
		)
		.is_ok()
	);
}

use std::path::Path;

use LibraryStore::Interface::Host;

use crate::Support::{
	Interface::HostOverride::{
		Override_Row::Fn as Override_Row,
		Sub_Row::Fn as Sub_Row,
	},
	Shared::Scratch::Fn as Scratch,
};
