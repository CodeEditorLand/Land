//! # Composite::Structure::Proposal::Proposal::Check_Shape: Proposal::Check_Shape

/// Check fields and collection uniqueness without the digest.
pub(super) fn Fn(Proposal:&super::Body) -> Result<(), String> {

	for (Label, Value) in [
		("id", &Proposal.ID),

		("title", &Proposal.Title),

		("intent", &Proposal.Intent),

		("owner", &Proposal.Owner),
	] {
		if Value.is_empty() {
			return Err(format!("proposal has no {Label}"));
		}

		if Value.contains('|')

			|| Value.contains('\n')

			|| Value.contains('\r')

		{
			return Err(format!("proposal {Label} contains a line delimiter"));
		}
	}

	let mut Names:Vec<&str> = Vec::new();

	for Each in &Proposal.Dialects {
		Each.Check()?;

		if Names.contains(&Each.Name.as_str()) {
			return Err(format!(
				"proposal `{}` repeats dialect `{}`",

				Proposal.ID, Each.Name
			));
		}

		Names.push(&Each.Name);
	}

	let mut IDs:Vec<&str> = Vec::new();

	for Each in &Proposal.Exports {
		Each.Check()?;

		if IDs.contains(&Each.ID.as_str()) {
			return Err(format!(
				"proposal `{}` repeats export `{}`",

				Proposal.ID, Each.ID
			));
		}

		IDs.push(&Each.ID);
	}

	let mut Node_IDs:Vec<&str> = Vec::new();

	for Each in &Proposal.Nodes {
		crate::Structure::Atlas::Node::Check::Fn(Each)?;

		if Node_IDs.contains(&Each.Body.ID.as_str()) {
			return Err(format!(
				"proposal `{}` repeats node `{}`",

				Proposal.ID, Each.Body.ID
			));
		}

		Node_IDs.push(&Each.Body.ID);
	}

	let mut Seen:Vec<&str> = Vec::new();

	for Each in &Proposal.Constraints {
		if Each.is_empty()

			|| Each.contains('|')

			|| Each.contains('\n')

			|| Each.contains('\r')

		{
			return Err(format!(
				"proposal `{}` has an invalid constraint",

				Proposal.ID
			));
		}

		if Seen.contains(&Each.as_str()) {
			return Err(format!(
				"proposal `{}` repeats constraint `{Each}`",

				Proposal.ID
			));
		}

		Seen.push(Each);
	}

	Ok(())
}
