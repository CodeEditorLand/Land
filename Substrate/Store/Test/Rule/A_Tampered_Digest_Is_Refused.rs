//! # LibraryStore::Test::Rule::A_Tampered_Digest_Is_Refused: A Tampered Digest Is Refused
//!
//! ## Contract
//!
//! - `Fn` pins the `A_Tampered_Digest_Is_Refused` case as authored.

use std::path::Path;
use LibraryStore::Projection::Probe;
use LibraryStore::Projection::Rule;
use crate::Support::Shared::Scratch::Fn as Scratch;
use crate::Support::Projection::Rule::Rule_Row::Fn as Rule_Row;

#[test]
fn Fn() {
	let mut Each = Rule_Row("R", "Rail/T", "Not", &["Rail/A"]);

	Each.Digest = String::from("0000");

	assert!(Rule::Validate::Fn(Path::new(""), &Each).is_err());
}
