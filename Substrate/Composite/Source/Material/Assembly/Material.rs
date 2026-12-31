//! # Composite::Material::Assembly::Material: Assembly::Material

impl Assembly {
	/// Add a material name.
	pub fn Material(&mut self, Name:&str) -> &mut Self {
		self.Materials.push(Name.to_string());

		self
	}
}

use super::MaterialAssembly as Assembly;
use crate::Material::Material::MaterialMaterial as Material;
