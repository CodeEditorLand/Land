//! # Composite::Vocabulary::Catalogue::Division::Name: Division::Name

use super::Enum as Division;

impl Division {
	/// The division's name.
	pub fn Name(self) -> &'static str {
		match self {
			Division::Survey => "Survey",

			Division::Notation => "Notation",

			Division::Archive => "Archive",

			Division::Reason => "Reason",

			Division::Formation => "Formation",

			Division::Fabrication => "Fabrication",

			Division::Motion => "Motion",

			Division::Continuity => "Continuity",

			Division::Exchange => "Exchange",

			Division::Custody => "Custody",

			Division::Interaction => "Interaction",

			Division::Evidence => "Evidence",
		}
	}
}
