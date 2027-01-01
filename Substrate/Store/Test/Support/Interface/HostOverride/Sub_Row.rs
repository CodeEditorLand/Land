//! # LibraryStore::Test::Support::Interface::HostOverride::Sub_Row: Sub Row fixture
//!
//! ## Contract
//!
//! - `Fn` provides the `Sub_Row` fixture.

pub fn Fn(
	ID: &str,

	From: &str,

	To: &str,

	State: &str,
) -> Host::Dispersion::Substitution::Type {
	let mut Each = Host::Dispersion::Substitution::Type {
		Contract: String::from("Host/Contract"),

		Digest: String::new(),

		From: String::from(From),

		ID: String::from(ID),

		State: String::from(State),

		To: String::from(To),

		Verification: String::from("cargo test -p Store --test HostOverride"),
	};

	Each.Digest = Host::Dispersion::Substitution::Digest_For::Fn(&Each);

	Each
}

use std::path::Path;

use LibraryStore::Interface::Host;

use crate::Support::Shared::Scratch::Fn as Scratch;
