//! # Composite::Material::Material::New: Material::New

impl Material {

	/// Build one material.
	pub fn New(
		Name:&str,

		Division:crate::Vocabulary::Catalogue::Division::Enum,

		Operation:&str,

		Input:&str,

		Output:&str,
	) -> Self {
		Self {
			Division,

			Input:Input.to_string(),

			Name:Name.to_string(),

			Operation:Operation.to_string(),

			Output:Output.to_string(),
		}
	}
}

use super::Struct as Material;

use crate::Vocabulary::Catalogue::Division::Enum as Division;
