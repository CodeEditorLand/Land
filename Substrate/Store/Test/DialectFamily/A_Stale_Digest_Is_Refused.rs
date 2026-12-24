//! # LibraryStore::Test::DialectFamily::A_Stale_Digest_Is_Refused: A Stale Digest Is Refused
//!
//! ## Contract
//!
//! - `Fn` pins the `A_Stale_Digest_Is_Refused` case as authored.

#[test]
fn Fn() {
	let mut Each = Row();

	Each.Operations.push(String::from("other"));

	assert!(Dialect::Validate(Path::new(""), &Each).is_err());
}

use std::path::Path;
use LibraryStore::Interface::Dialect;
use crate::Support::Shared::Scratch::Fn as Scratch;
use crate::Support::Interface::DialectFamily::Row::Fn as Row;
