//! # Composite::Material::Assembly::New: Assembly::New

impl Assembly {
	/// Build one assembly from its name alone.
	pub fn New(Name: &str) -> Self {
		Self { Name: Name.to_string(), ..Self::default() }
	}
}

use super::MaterialAssembly as Assembly;
