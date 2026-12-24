//! # LibraryStore::Test::RecurseFamily::Proposal_Round_Trips_And_Refuses_Bad_Rows: Proposal Round Trips And Refuses Bad Rows
//!
//! ## Contract
//!
//! - `Fn` pins the `Proposal_Round_Trips_And_Refuses_Bad_Rows` case as authored.

use std::path::Path;
use LibraryStore::Interface::Proposal;
use LibraryStore::Interface::Reading;
use crate::Support::Shared::Scratch::Fn as Scratch;
use crate::Support::Interface::RecurseFamily::Proposal_Row::Fn as Proposal_Row;

#[test]
fn Fn() {
	let At = Scratch("recurse-proposal-round-trip");

	let Each = Proposal_Row();

	Proposal::Validate(Path::new(""), &Each).expect("valid proposal row");

	Proposal::Write(&At, &[Each.clone()]).expect("write");

	assert_eq!(Proposal::Read(&At).expect("read"), vec![Each.clone()]);

	let mut Stale = Each.clone();

	Stale.Digest = String::from("stale");

	assert!(Proposal::Validate(Path::new(""), &Stale).is_err());

	let mut Status = Each;

	Status.Status = String::from("Unknown");

	assert!(Proposal::Validate(Path::new(""), &Status).is_err());

	let _ = std::fs::remove_file(&At);
}
