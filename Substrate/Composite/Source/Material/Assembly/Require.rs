//! # Composite::Material::Assembly::Require: Assembly::Require

use super::Struct as Assembly;

impl Assembly {
	/// Add a required provider key.
	pub fn Require(&mut self, Key:&str) -> &mut Self {
		self.Requires.push(Key.to_string());

		self
	}
}
