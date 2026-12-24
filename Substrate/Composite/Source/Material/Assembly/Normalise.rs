//! # Composite::Material::Assembly::Normalise: Assembly::Normalise

use super::Struct as Assembly;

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
