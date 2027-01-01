//! # Composite::Vocabulary::Catalogue::Division::Has_Operation: Division::Has_Operation

impl Division {

	/// Whether the Division owns the given Operation.
	pub fn Has_Operation(self, Operation:&str) -> bool {
		self.Operations().into_iter().any(|Each| Each == Operation)
	}
}

use super::CatalogueDivision as Division;
