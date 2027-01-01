//! # LibraryStore::Test::Support::Interface::Host::Resource_Key: Resource Key fixture
//!
//! ## Contract
//!
//! - `Fn` provides the `Resource_Key` fixture.

/// The tauri resource key of a repo-relative source address (relative to
/// `Element/Mountain`, where `tauri.conf.json` lives).
pub fn Fn(From: &str) -> String {
	match From.strip_prefix("Element/Mountain/") {
		Some(Rest) => Rest.to_string(),

		None => {
			match From.strip_prefix("Element/") {
				Some(Rest) => format!("../{Rest}"),

				None => From.to_string(),
			}
		},
	}
}

use crate::Support::Shared::Fixture::SharedFixture as Fixture;
