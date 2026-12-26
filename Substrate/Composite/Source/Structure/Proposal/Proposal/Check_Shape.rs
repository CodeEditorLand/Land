//! # Composite::Structure::Proposal::Proposal::Check_Shape: Proposal::Check_Shape

impl Proposal {

	/// Check fields and collection uniqueness without the digest.
	pub(super) fn Check_Shape(&self) -> Result<(), String> {
		for (Label, Value) in [
			("id", &self.ID),

			("title", &self.Title),

			("intent", &self.Intent),

			("owner", &self.Owner),
		] {
			if Value.is_empty() {
				return Err(format!("proposal has no {Label}"));
			}

			if Value.contains('|')

				|| Value.contains('\n')

				|| Value.contains('\r')

			{
				return Err(format!(
					"proposal {Label} contains a line delimiter"
				));
			}
		}

		let mut Names:Vec<&str> = Vec::new();

		for Each in &self.Dialects {
			Each.Check()?;

			if Names.contains(&Each.Name.as_str()) {
				return Err(format!(
					"proposal `{}` repeats dialect `{}`",

					self.ID, Each.Name
				));
			}

			Names.push(&Each.Name);
		}

		let mut IDs:Vec<&str> = Vec::new();

		for Each in &self.Exports {
			Each.Check()?;

			if IDs.contains(&Each.ID.as_str()) {
				return Err(format!(
					"proposal `{}` repeats export `{}`",

					self.ID, Each.ID
				));
			}

			IDs.push(&Each.ID);
		}

		let mut Node_IDs:Vec<&str> = Vec::new();

		for Each in &self.Nodes {
			Each.Check()?;

			if Node_IDs.contains(&Each.ID.as_str()) {
				return Err(format!(
					"proposal `{}` repeats node `{}`",

					self.ID, Each.ID
				));
			}

			Node_IDs.push(&Each.ID);
		}

		let mut Seen:Vec<&str> = Vec::new();

		for Each in &self.Constraints {
			if Each.is_empty()

				|| Each.contains('|')

				|| Each.contains('\n')

				|| Each.contains('\r')

			{
				return Err(format!(
					"proposal `{}` has an invalid constraint",

					self.ID
				));
			}

			if Seen.contains(&Each.as_str()) {
				return Err(format!(
					"proposal `{}` repeats constraint `{Each}`",

					self.ID
				));
			}

			Seen.push(Each);
		}

		Ok(())
	}
}

use super::Struct as Proposal;
