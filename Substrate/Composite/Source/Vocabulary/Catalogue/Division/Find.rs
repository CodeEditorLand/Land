//! # Composite::Vocabulary::Catalogue::Division::Find: Division::Find

impl Division {

	/// The Division with the given name.
	pub fn Find(Name:&str) -> Option<Division> {
		Division::All().into_iter().find(|Each| Each.Name() == Name)
	}
}

use super::CatalogueDivision as Division;

use crate::Vocabulary::Predicate::Compose::All::ComposeAll as All;
