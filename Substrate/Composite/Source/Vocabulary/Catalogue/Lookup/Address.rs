//! # Composite::Vocabulary::Catalogue::Lookup::Address: Address

/// Build the address for a Division and one of its Operations.
pub fn Fn(Division: Division, Operation: &str) -> Option<String> {
	if !Division.Has_Operation(Operation) {
		return None;
	}

	Some(format!("{}/{Operation}", Division.Name()))
}

use crate::Vocabulary::Catalogue::Division::CatalogueDivision as Division;
