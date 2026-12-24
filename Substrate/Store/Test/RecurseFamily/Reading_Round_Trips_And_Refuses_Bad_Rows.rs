//! # LibraryStore::Test::RecurseFamily::Reading_Round_Trips_And_Refuses_Bad_Rows: Reading Round Trips And Refuses Bad Rows
//!
//! ## Contract
//!
//! - `Fn` pins the `Reading_Round_Trips_And_Refuses_Bad_Rows` case as authored.

use std::path::Path;
use LibraryStore::Interface::Proposal;
use LibraryStore::Interface::Reading;
use crate::Support::Shared::Scratch::Fn as Scratch;
use crate::Support::Interface::RecurseFamily::Reading_Row::Fn as Reading_Row;

#[test]
fn Fn() {
	let At = Scratch("recurse-reading-round-trip");

	let Each = Reading_Row();

	Reading::Validate(Path::new(""), &Each).expect("valid reading row");

	Reading::Write(&At, &[Each.clone()]).expect("write");

	assert_eq!(Reading::Read(&At).expect("read"), vec![Each.clone()]);

	let mut Stale = Each.clone();

	Stale.Digest = String::from("stale");

	assert!(Reading::Validate(Path::new(""), &Stale).is_err());

	let mut Header = Each;

	Header.Text = String::from("Proposal|other\nPlacement|mlir-guard");

	assert!(Reading::Validate(Path::new(""), &Header).is_err());

	let _ = std::fs::remove_file(&At);
}
