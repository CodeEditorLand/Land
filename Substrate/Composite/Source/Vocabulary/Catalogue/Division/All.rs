//! # Composite::Vocabulary::Catalogue::Division::All: Division::All

impl Division {

	/// Every Division in numbered order.
	pub fn All() -> [Division; 12] {
		[
			Division::Survey,

			Division::Notation,

			Division::Archive,

			Division::Reason,

			Division::Formation,

			Division::Fabrication,

			Division::Motion,

			Division::Continuity,

			Division::Exchange,

			Division::Custody,

			Division::Interaction,

			Division::Evidence,
		]
	}
}

use super::CatalogueDivision as Division;

use crate::Vocabulary::Predicate::Compose::All::ComposeAll as All;
