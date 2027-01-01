//! # Composite::Vocabulary::Catalogue::Division::From_Number: Division::From_Number

impl Division {

	/// The Division with the given two-digit number.
	pub fn From_Number(Number:&str) -> Option<Division> {
		Division::All().into_iter().find(|Each| Each.Number() == Number)
	}
}

use super::CatalogueDivision as Division;

use crate::Vocabulary::Predicate::Compose::All::ComposeAll as All;
