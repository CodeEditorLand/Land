//! # Graph::Structure::Connective::Validate: Connective::Validate

impl Connective {
	/// Check that every node and connection endpoint is valid and present.
	pub fn Validate(&self) -> Result<(), String> {
		for Each in &self.Nodes {
			Each.Check()?;
		}

		for Each in &self.Connections {
			Each.Check()?;

			if !self.Has(&Each.From) {
				return Err(format!(
					"connection from `{}` starts at a missing node",
					Each.From.Key()
				));
			}

			if !self.Has(&Each.To) {
				return Err(format!(
					"connection to `{}` ends at a missing node",
					Each.To.Key()
				));
			}
		}

		Ok(())
	}
}

use super::StructureConnective as Connective;
