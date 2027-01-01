//! # LibraryStore::Test::ExportFamily::A_Valid_Export_Is_Accepted_And_Round_Trips: A Valid Export Is Accepted And Round Trips
//!
//! ## Contract
//!
//! - `Fn` pins the `A_Valid_Export_Is_Accepted_And_Round_Trips` case as
//!   authored.

#[test]
fn Fn() {

	let At = Scratch("export-family-round-trip");

	let Each = Row();

	Export::Validate(Path::new(""), &Each).expect("valid row");

	Export::Write(&At, &[Each.clone()]).expect("write");

	assert_eq!(Export::Read(&At).expect("read"), vec![Each]);

	let _ = std::fs::remove_file(&At);
}

use std::path::Path;

use LibraryStore::Interface::Export;

use crate::Support::{
	Interface::ExportFamily::Row::Fn as Row,
	Shared::Scratch::Fn as Scratch,
};
