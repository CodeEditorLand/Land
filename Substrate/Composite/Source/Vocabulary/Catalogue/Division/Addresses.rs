//! # Composite::Vocabulary::Catalogue::Division::Addresses: Division::Addresses

impl Division {

	/// Every Operation in this Division as `Division/Operation`.
	pub fn Addresses(self) -> [String; 4] {
		let Operations = self.Operations();

		[
			format!("{}/{}", self.Name(), Operations[0]),

			format!("{}/{}", self.Name(), Operations[1]),

			format!("{}/{}", self.Name(), Operations[2]),

			format!("{}/{}", self.Name(), Operations[3]),
		]
	}
}

use super::CatalogueDivision as Division;

use crate::Material::Addresses::Fn as Addresses;
