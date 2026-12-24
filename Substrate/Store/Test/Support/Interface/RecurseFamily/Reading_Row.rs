//! # LibraryStore::Test::Support::Interface::RecurseFamily::Reading_Row: Reading Row fixture
//!
//! ## Contract
//!
//! - `Fn` provides the `Reading_Row` fixture.

/// One valid reading row.
pub fn Fn() -> Reading::Type {
	Reading::New::Fn(
		"proposal.test",
		"mlir-guard",
		"Proposal|proposal.test\nPlacement|mlir-guard\nChecks|0",
	)
}

use std::path::Path;
use LibraryStore::Interface::Proposal;
use LibraryStore::Interface::Reading;
use crate::Support::Shared::Scratch::Fn as Scratch;
