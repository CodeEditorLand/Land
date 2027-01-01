//! # Composite::Material::Assembly::Is_Empty: Assembly::Is_Empty

impl Assembly {

	/// Whether the assembly names no material and no nested assembly.
	pub fn Is_Empty(&self) -> bool {
		self.Materials.is_empty() && self.Assemblies.is_empty()
	}
}

use super::MaterialAssembly as Assembly;
