//! # LibraryStore::Test::State::an_empty_family_id_or_digest_is_refused: an empty family id or digest is refused
//!
//! ## Contract
//!
//! - `Fn` pins the `an_empty_family_id_or_digest_is_refused` case as authored.

use std::path::Path;
use LibraryStore::Lifecycle::State;
use crate::Support::Shared::Scratch::Fn as Scratch;
use crate::Support::Lifecycle::State::Start::Fn as Start;

#[test]
fn Fn() {
	let mut Each = Start();

	Each.Family.clear();

	assert!(State::Validate(Path::new(""), &Each).is_err());

	let mut Each = Start();

	Each.ID.clear();

	assert!(State::Validate(Path::new(""), &Each).is_err());

	let mut Each = Start();

	Each.ContentDigest.clear();

	assert!(State::Validate(Path::new(""), &Each).is_err());
}
