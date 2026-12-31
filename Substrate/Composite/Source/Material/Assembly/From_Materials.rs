//! # Composite::Material::Assembly::From_Materials: Assembly::From_Materials

impl Assembly {
	/// Build one assembly from its name, materials and required/provided keys.
	pub fn From_Materials(
		Name:&str,

		Materials:&[Material],

		Requires:&[&str],

		Provides:&[&str],
	) -> Self {
		let mut Out = Self::New(Name);

		for Each in Materials {
			Out.Material(&Each.Name);
		}

		for Each in Requires {
			Out.Require(Each);
		}

		for Each in Provides {
			Out.Provide(Each);
		}

		Out
	}
}

use super::MaterialAssembly as Assembly;
use crate::Material::Material::MaterialMaterial as Material;
