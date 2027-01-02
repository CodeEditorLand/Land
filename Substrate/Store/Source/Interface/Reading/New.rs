//! # LibraryStore::Interface::Reading::New: build one reading row and compute its digest

/// Build one reading row and compute its digest.
pub fn Fn(Proposal: &str, Placement: &str, Text: &str) -> Type {
	let mut Row = Type {
		Proposal: Proposal.to_string(),

		Placement: Placement.to_string(),

		Text: Text.to_string(),

		Digest: String::new(),
	};

	Row.Digest = Digest_For::Fn(&Row);

	Row
}

use super::*;
