//! # LibraryStore::Test::HostOverride::A_Complete_Override_And_Substitution_Validate: A Complete Override And Substitution Validate
//!
//! ## Contract
//!
//! - `Fn` pins the `A_Complete_Override_And_Substitution_Validate` case as authored.

use std::path::Path;
use LibraryStore::Interface::Host;
use crate::Support::Shared::Scratch::Fn as Scratch;
use crate::Support::Interface::HostOverride::Override_Row::Fn as Override_Row;
use crate::Support::Interface::HostOverride::Sub_Row::Fn as Sub_Row;

#[test]
fn Fn() {
	let Each = Override_Row("Tauri/Clipboard/macOS", "Clipboard", 10, "");

	assert!(Host::Dispersion::Override::Validate(Path::new(""), &Each).is_ok());

	let Each = Sub_Row("Tauri-to-GPUI", "Tauri", "GPUI", "Active");

	assert!(Host::Dispersion::Substitution::Validate(Path::new(""), &Each).is_ok());
}
