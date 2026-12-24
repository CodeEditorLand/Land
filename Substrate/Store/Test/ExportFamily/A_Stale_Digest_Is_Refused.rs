//! # LibraryStore::Test::ExportFamily::A_Stale_Digest_Is_Refused: A Stale Digest Is Refused
//!
//! ## Contract
//!
//! - `Fn` pins the `A_Stale_Digest_Is_Refused` case as authored.

use std::path::Path;
use LibraryStore::Interface::Export;
use crate::Support::Shared::Scratch::Fn as Scratch;
use crate::Support::Interface::ExportFamily::Row::Fn as Row;

#[test]
fn Fn() {
	let mut Each = Row();

	Each.Provides.push(String::from("other"));

	assert!(Export::Validate(Path::new(""), &Each).is_err());
}
