//! # LibraryStore::Test::HostOverride::Override_Refuses_Bad_Precedence_Port_Host_And_Digest: Override Refuses Bad Precedence Port Host And Digest
//!
//! ## Contract
//!
//! - `Fn` pins the `Override_Refuses_Bad_Precedence_Port_Host_And_Digest` case as authored.

use std::path::Path;
use LibraryStore::Interface::Host;
use crate::Support::Shared::Scratch::Fn as Scratch;
use crate::Support::Interface::HostOverride::Provider::Fn as Provider;
use crate::Support::Interface::HostOverride::Override_Row::Fn as Override_Row;

#[test]
fn Fn() {
	let mut Each = Override_Row("O", "Clipboard", 0, "");

	assert!(Host::Dispersion::Override::Validate(Path::new(""), &Each).is_err());

	let mut Each = Override_Row("O", "Teleport", 1, "");

	assert!(Host::Dispersion::Override::Validate(Path::new(""), &Each).is_err());

	let mut Each = Override_Row("O", "Clipboard", 1, "");

	Each.Host = String::from("Nowhere");

	Each.Digest = Host::Dispersion::Override::Digest_For::Fn(&Each);

	assert!(Host::Dispersion::Override::Validate(Path::new(""), &Each).is_err());

	let mut Each = Override_Row("O", "Clipboard", 1, "");

	Each.Provider = String::from("Nowhere");

	Each.Digest = Host::Dispersion::Override::Digest_For::Fn(&Each);

	assert!(Host::Dispersion::Override::Validate(Path::new(""), &Each).is_err());

	let mut Each = Override_Row("O", "Clipboard", 1, "");

	Each.Digest = String::from("0000");

	assert!(Host::Dispersion::Override::Validate(Path::new(""), &Each).is_err());
}
