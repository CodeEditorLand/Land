//! # Composite::Vocabulary::Catalogue::Division::Find: Division::Find

impl Division {
	/// The Division with the given name.
	pub fn Find(Name: &str) -> Option<Division> {
		Division::From_Str(Name)
	}
}

use super::CatalogueDivision as Division;
