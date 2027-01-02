//! # Composite::Vocabulary::Catalogue::Division::All: Division::All

impl Division {
	/// Every Division in numbered order.
	pub fn All() -> [Division; Division::ALL.len()] {
		Division::ALL.try_into().unwrap()
	}
}

use super::CatalogueDivision as Division;
