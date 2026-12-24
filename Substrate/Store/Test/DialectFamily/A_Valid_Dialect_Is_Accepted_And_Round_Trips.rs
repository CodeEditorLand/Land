//! # LibraryStore::Test::DialectFamily::A_Valid_Dialect_Is_Accepted_And_Round_Trips: A Valid Dialect Is Accepted And Round Trips
//!
//! ## Contract
//!
//! - `Fn` pins the `A_Valid_Dialect_Is_Accepted_And_Round_Trips` case as authored.

use std::path::Path;
use LibraryStore::Interface::Dialect;
use crate::Support::Shared::Scratch::Fn as Scratch;
use crate::Support::Interface::DialectFamily::Row::Fn as Row;

#[test]
fn Fn() {
	let At = Scratch("dialect-family-round-trip");

	let Each = Row();

	Dialect::Validate(Path::new(""), &Each).expect("valid row");

	Dialect::Write(&At, &[Each.clone()]).expect("write");

	let Read = Dialect::Read(&At).expect("read");

	assert_eq!(Read, vec![Each]);

	let _ = std::fs::remove_file(&At);
}
