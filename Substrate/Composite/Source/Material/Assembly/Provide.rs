//! # Composite::Material::Assembly::Provide: Assembly::Provide

impl Assembly {
	/// Add a provided key.
	pub fn Provide(&mut self, Key: &str) -> &mut Self {
		self.Provides.push(Key.to_string());

		self
	}
}

use super::MaterialAssembly as Assembly;
