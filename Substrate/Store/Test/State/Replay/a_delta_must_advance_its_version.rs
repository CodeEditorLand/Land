//! # LibraryStore::Test::State::Replay::a_delta_must_advance_its_version: a delta must advance its version
//!
//! ## Contract
//!
//! - `Fn` pins the `a_delta_must_advance_its_version` case as authored.

#[test]
fn Fn() {
	assert!(
		Delta::Validate(
			std::path::Path::new(""),
			&Delta::Type {
				AfterDigest: String::from("d1"),

				BeforeDigest: String::from("d0"),

				Changes: Vec::new(),

				DirtyFrom: false,

				DirtyTo: true,

				State: Start().Key(),

				VersionFrom: 1,

				VersionTo: 1,
			}
		)
		.is_err()
	);
}

use LibraryStore::Lifecycle::{Delta, State};

use crate::Support::Lifecycle::State::Start::Fn as Start;
