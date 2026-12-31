//! # Composite::Material::Material::Parse: Material::Parse

impl Material {
	/// Parse a material from its single-line text form.
	pub fn Parse(Text:&str) -> Option<Self> {
		let Parts:Vec<&str> = Text.split('|').collect();

		if Parts.len() != 5 {
			return None;
		}

		let Out = Self::New(
			Parts[0],
			crate::Vocabulary::Catalogue::Division::CatalogueDivision::Find(Parts[1])?,
			Parts[2],
			Parts[3],
			Parts[4],
		);

		Out.Check().ok()?;

		Some(Out)
	}
}

use super::MaterialMaterial as Material;
use crate::Vocabulary::Catalogue::Division::CatalogueDivision as Division;
