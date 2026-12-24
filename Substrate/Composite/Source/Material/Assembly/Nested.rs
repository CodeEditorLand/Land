//! # Composite::Material::Assembly::Nested: Assembly::Nested

use super::Struct as Assembly;

impl Assembly {
	/// Add a nested assembly name.
	pub fn Nested(&mut self, Name:&str) -> &mut Self {
		self.Assemblies.push(Name.to_string());

		self
	}
}
