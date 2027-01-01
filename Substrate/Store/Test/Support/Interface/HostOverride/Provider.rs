//! # LibraryStore::Test::Support::Interface::HostOverride::Provider: Provider fixture
//!
//! ## Contract
//!
//! - `Fn` provides the `Provider` fixture.

pub fn Fn() -> Host::Dispersion::Provider::Type {

	Host::Dispersion::Provider::Defaults()
		.into_iter()
		.next()
		.expect("the Tauri provider is declared")
}

use std::path::Path;

use LibraryStore::Interface::Host;

use crate::Support::Shared::Scratch::Fn as Scratch;
