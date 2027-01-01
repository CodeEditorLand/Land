//! # Composite::Vocabulary::Catalogue::Lookup::All_Addresses: All_Addresses

/// All 48 operation addresses in Division order.
pub fn Fn() -> Vec<String> {

	let mut Out = Vec::with_capacity(48);

	for Division in Division::All() {
		Out.extend(Division.Addresses());
	}

	Out
}

use crate::{
	Material::Addresses::Fn as Addresses,
	Vocabulary::{
		Catalogue::Division::CatalogueDivision as Division,
		Predicate::Compose::All::ComposeAll as All,
	},
};
