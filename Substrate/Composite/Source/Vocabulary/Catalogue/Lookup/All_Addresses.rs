//! # Composite::Vocabulary::Catalogue::Lookup::All_Addresses: All_Addresses

use crate::Material::Addresses::Fn as Addresses;
use crate::Vocabulary::Catalogue::Division::Enum as Division;
use crate::Vocabulary::Predicate::Compose::All::Struct as All;

/// All 48 operation addresses in Division order.
pub fn Fn() -> Vec<String> {
	let mut Out = Vec::with_capacity(48);

	for Division in Division::All() {
		Out.extend(Division.Addresses());
	}

	Out
}
