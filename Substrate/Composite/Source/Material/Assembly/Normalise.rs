//! # Composite::Material::Assembly::Normalise: Assembly::Normalise

impl Assembly {

	/// The assembly with every list in canonical order.
	pub fn Normalise(&self) -> Self {
		let mut Out = self.clone();

		Out.Materials.sort();

		Out.Assemblies.sort();

		Out.Requires.sort();

		Out.Provides.sort();

		Out
	}
}

use super::MaterialAssembly as Assembly;
