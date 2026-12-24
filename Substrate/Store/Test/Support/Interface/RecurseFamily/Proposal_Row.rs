//! # LibraryStore::Test::Support::Interface::RecurseFamily::Proposal_Row: Proposal Row fixture
//!
//! ## Contract
//!
//! - `Fn` provides the `Proposal_Row` fixture.

/// One valid proposal row.
pub fn Fn() -> Proposal::Type {
	let Record = Composite::Structure::Proposal::Proposal::Struct::New(
		"proposal.test",
		"Test proposal",
		"Test intent",
		"Test",
		vec![],
		vec![],
		vec![],
		vec![],
	)
	.expect("proposal");

	Proposal::From_Proposal::Fn(&Record)
}

use std::path::Path;
use LibraryStore::Interface::Proposal;
use LibraryStore::Interface::Reading;
use crate::Support::Shared::Scratch::Fn as Scratch;
