//! # LibraryStore::Interface::Proposal::From_Proposal

/// The store row for one pure proposal, starting at `Proposed`.
pub fn Fn(Each:&Composite::Structure::Proposal::Proposal::ProposalProposal) -> Type {
	Type {
		ID:Each.ID.clone(),

		Title:Each.Title.clone(),

		Intent:Each.Intent.clone(),

		Owner:Each.Owner.clone(),

		Status:String::from("Proposed"),

		Text:Each.Text(),

		Digest:Each.Digest.clone(),
	}
}

use super::*;
