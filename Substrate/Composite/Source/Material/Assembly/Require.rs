//! # Composite::Material::Assembly::Require: Assembly::Require

impl Assembly {

	/// Add a required provider key.
	pub fn Require(&mut self, Key:&str) -> &mut Self {
		self.Requires.push(Key.to_string());

		self
	}
}

use super::MaterialAssembly as Assembly;
