//! # Composite::Vocabulary::Catalogue::Validate: Validate

use crate::Material::Addresses::Fn as Addresses;
use crate::Vocabulary::Catalogue::Division::Enum as Division;
use crate::Vocabulary::Catalogue::Lookup::Address::Fn as Address;
use crate::Vocabulary::Predicate::Compose::All::Struct as All;

/// Check the catalogue shape: twelve Divisions, four Operations each and
/// forty-eight unique addresses.
pub fn Fn() -> Result<(), String> {
	let Divisions = Division::All();

	if Divisions.len() != 12 {
		return Err(format!(
			"Composite catalogue has {} Divisions, expected 12",
			Divisions.len()
		));
	}

	let mut Seen = bbtree::unsync::BBTreeSet::new();

	for Division in Divisions {
		let Addresses = Division.Addresses();

		if Addresses.len() != 4 {
			return Err(format!(
				"Division `{}` has {} Operations, expected 4",
				Division.Name(),
				Addresses.len()
			));
		}

		for Address in Addresses {
			if !Seen.insert(Address.clone()) {
				return Err(format!(
					"Composite address `{Address}` is declared twice"
				));
			}
		}
	}

	Ok(())
}
