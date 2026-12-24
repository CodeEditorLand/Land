//! # Composite::Vocabulary::Catalogue::Lookup::Resolve: Resolve

/// Resolve a `Division/Operation` address to its Division and Operation.
pub fn Fn(Address:&str) -> Option<(Division, &'static str)> {
	let (Division_Name, Operation) = Address.split_once('/')?;

	let Division = Division::Find(Division_Name)?;

	Division
		.Operations()
		.into_iter()
		.find(|Each| *Each == Operation)
		.map(|Each| (Division, Each))
}

use crate::Vocabulary::Catalogue::Division::Enum as Division;
use crate::Vocabulary::Catalogue::Lookup::Resolve::Fn as Resolve;
use crate::Vocabulary::Catalogue::Lookup::Address::Fn as Address;
