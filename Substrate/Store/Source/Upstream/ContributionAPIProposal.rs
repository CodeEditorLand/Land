//! # LibraryStore::Upstream::ContributionAPIProposal: upstream API proposals
//!
//! ## Contract
//!
//! - `ContributionAPIProposal` rows MUST record one API proposal: `ID` and
//!   `Proposal` (the upstream proposal declaration URL).
//! - The row key MUST be `ID`.
//! - A row without an id or proposal MUST be refused.

Family! {

	ContributionAPIProposal,

	Schema: "Land.Knowledge.ContributionAPIProposal/dev",

	Table: Tabular::Storage::Table::Upstream::ContributionAPIProposal::Const,

	Title: "ContributionAPIProposals",

	Projection: "contributionAPIProposals",

	Key_Mode: Summary,

	Field {
		/// The API proposal id.
		ID: String,

		/// The upstream proposal declaration URL.
		Proposal: String,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.ID.is_empty() || Each.Proposal.is_empty() {
			return Err(String::from(
				"an API proposal contribution needs an id and proposal",
			));
		}

		Ok(())
	},

	Message: "every API proposal contribution names its id and proposal",
}

use std::path::Path;

use Tabular::Storage::Table;
