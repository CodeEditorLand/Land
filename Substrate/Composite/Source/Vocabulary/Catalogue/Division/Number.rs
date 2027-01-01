//! # Composite::Vocabulary::Catalogue::Division::Number: Division::Number

impl Division {

	/// The two-digit division number.
	pub fn Number(self) -> &'static str {
		match self {
			Division::Survey => "01",

			Division::Notation => "02",

			Division::Archive => "03",

			Division::Reason => "04",

			Division::Formation => "05",

			Division::Fabrication => "06",

			Division::Motion => "07",

			Division::Continuity => "08",

			Division::Exchange => "09",

			Division::Custody => "10",

			Division::Interaction => "11",

			Division::Evidence => "12",
		}
	}
}

use super::CatalogueDivision as Division;
