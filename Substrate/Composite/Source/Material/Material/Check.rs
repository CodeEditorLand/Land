//! # Composite::Material::Material::Check: Material::Check

impl Material {
	/// Check that the material names an operation and both kinds.
	pub fn Check(&self) -> Result<(), String> {
		if self.Name.is_empty() {
			return Err(String::from("material has no name"));
		}

		for (Label, Value) in [
			("name", &self.Name),
			("operation", &self.Operation),
			("input", &self.Input),
			("output", &self.Output),
		] {
			if Value.contains('|')
				|| Value.contains('\n')
				|| Value.contains('\r')
			{
				return Err(format!(
					"material `{}` {Label} contains a delimiter",
					self.Name
				));
			}
		}

		if self.Operation.is_empty() {
			return Err(format!("material `{}` has no Operation", self.Name));
		}

		if !self.Division.Has_Operation(&self.Operation) {
			return Err(format!(
				"material `{}` names Operation `{}` outside Division `{}`",
				self.Name,
				self.Operation,
				self.Division.Name()
			));
		}

		if self.Input.is_empty() || self.Output.is_empty() {
			return Err(format!(
				"material `{}` must name its input and output kinds",
				self.Name
			));
		}

		Ok(())
	}
}

use super::MaterialMaterial as Material;
use crate::Vocabulary::Catalogue::Division::CatalogueDivision as Division;
