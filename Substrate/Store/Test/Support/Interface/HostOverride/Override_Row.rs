//! # LibraryStore::Test::Support::Interface::HostOverride::Override_Row: Override Row fixture
//!
//! ## Contract
//!
//! - `Fn` provides the `Override_Row` fixture.

pub fn Fn(
	ID: &str,

	Port: &str,

	Precedence: u32,

	Guard: &str,
) -> Host::Dispersion::Override::Type {
	let mut Each = Host::Dispersion::Override::Type {
		Contract: String::from("Host/Contract"),

		Derivation: String::from("test"),

		Digest: String::new(),

		Guard: String::from(Guard),

		Host: String::from("Tauri"),

		ID: String::from(ID),

		Port: String::from(Port),

		Precedence,

		Provider: String::from("Tauri"),
	};

	Each.Digest = Host::Dispersion::Override::Digest_For::Fn(&Each);

	Each
}

use std::path::Path;

use LibraryStore::Interface::Host;

use crate::Support::Shared::Scratch::Fn as Scratch;
