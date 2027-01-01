//! # LibraryStore::Test::Support::Interface::HostOverride::High_Clone: High Clone fixture
//!
//! ## Contract
//!
//! - `Fn` provides the `High_Clone` fixture.

pub fn Fn(
	Low: &Host::Dispersion::Override::Type,
) -> Host::Dispersion::Override::Type {
	let mut Copy = Low.clone();

	Copy.ID = String::from("O/High-2");

	Copy.Precedence = 10;

	Copy.Digest = Host::Dispersion::Override::Digest_For::Fn(&Copy);

	Copy
}

use std::path::Path;

use LibraryStore::Interface::Host;

use crate::Support::Shared::Scratch::Fn as Scratch;
