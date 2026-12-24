//! # Composite::Material::Assembly::Text: Assembly::Text

use super::Struct as Assembly;

impl Assembly {
	/// The assembly's single-line text form.
	pub fn Text(&self) -> String {
		format!(
			"{}|m:{}|a:{}|r:{}|p:{}",
			self.Name,
			self.Materials.join(","),
			self.Assemblies.join(","),
			self.Requires.join(","),
			self.Provides.join(",")
		)
	}
}
