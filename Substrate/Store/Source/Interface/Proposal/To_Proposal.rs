//! # LibraryStore::Interface::Proposal::To_Proposal: the pure proposal behind one store row

/// The pure proposal behind one store row.
pub fn Fn(
	Each: &Type,
) -> Result<Composite::Structure::Proposal::Proposal::Struct, String> {
	let Parsed =
		Composite::Structure::Proposal::Proposal::Parse::Fn(&Each.Text)?;

	if Parsed.Body.ID != Each.ID
		|| Parsed.Body.Title != Each.Title
		|| Parsed.Body.Intent != Each.Intent
		|| Parsed.Body.Owner != Each.Owner
	{
		return Err(format!(
			"proposal row `{}` fields do not match its text",
			Each.ID
		));
	}

	Ok(Parsed)
}

use super::*;
