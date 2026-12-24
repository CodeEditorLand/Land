//! # Composite::Material::Assembly::Provide: Assembly::Provide

use super::Struct as Assembly;

impl Assembly {
	/// Add a provided key.
	pub fn Provide(&mut self, Key:&str) -> &mut Self {
		self.Provides.push(Key.to_string());

		self
	}
}
