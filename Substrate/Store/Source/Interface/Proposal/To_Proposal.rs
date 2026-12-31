//! # LibraryStore::Interface::Proposal::To_Proposal

/// The pure proposal behind one store row.
pub fn Fn(
	Each:&Type,
) -> Result<Composite::Structure::Proposal::Proposal::ProposalProposal, String> {
	let Parsed =
		Composite::Structure::Proposal::Proposal::ProposalProposal::Parse(&Each.Text)?;

	if Parsed.ID != Each.ID
		|| Parsed.Title != Each.Title
		|| Parsed.Intent != Each.Intent
		|| Parsed.Owner != Each.Owner
	{
		return Err(format!(
			"proposal row `{}` fields do not match its text",
			Each.ID
		));
	}

	Ok(Parsed)
}

use super::*;
