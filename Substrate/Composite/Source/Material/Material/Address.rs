//! # Composite::Material::Material::Address: Material::Address

impl Material {
	/// The material's `Division/Operation` address, when the Operation belongs
	/// to the Division.
	pub fn Address(&self) -> Option<String> {
		crate::Vocabulary::Catalogue::Lookup::Address::Fn(
			self.Division,
			&self.Operation,
		)
	}
}

use super::MaterialMaterial as Material;
use crate::Vocabulary::Catalogue::{
	Division::CatalogueDivision as Division,
	Lookup::Address::Fn as Address,
};
