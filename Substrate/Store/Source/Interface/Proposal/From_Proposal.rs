//! # LibraryStore::Interface::Proposal::From_Proposal: the store row for one pure proposal, starting at `Proposed`

/// The store row for one pure proposal, starting at `Proposed`.
pub fn Fn(Each: &Composite::Structure::Proposal::Proposal::Struct) -> Type {
	Type {
		ID: Each.Body.ID.clone(),

		Title: Each.Body.Title.clone(),

		Intent: Each.Body.Intent.clone(),

		Owner: Each.Body.Owner.clone(),

		Status: String::from("Proposed"),

		Text: Composite::Structure::Proposal::Proposal::Text::Fn(Each),

		Digest: Each.Body.Digest.clone(),
	}
}

use super::*;
