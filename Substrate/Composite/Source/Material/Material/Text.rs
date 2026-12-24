//! # Composite::Material::Material::Text: Material::Text

use super::Struct as Material;
use crate::Vocabulary::Catalogue::Division::Enum as Division;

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
