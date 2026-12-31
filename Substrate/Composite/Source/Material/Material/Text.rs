//! # Composite::Material::Material::Text: Material::Text

impl Material {
	/// The material's single-line text form.
	pub fn Text(&self) -> String {
		format!(
			"{}|{}|{}|{}|{}",
			self.Name,
			self.Division.Name(),
			self.Operation,
			self.Input,
			self.Output
		)
	}
}

use super::MaterialMaterial as Material;
use crate::Vocabulary::Catalogue::Division::CatalogueDivision as Division;
