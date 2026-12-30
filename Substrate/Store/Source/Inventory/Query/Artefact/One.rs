//! # LibraryStore::Inventory::Query::Artefact::One

/// One artefact by element and kind.
#[salsa::tracked]
pub fn Fn(
	Database:&dyn super::super::Database::Trait::Trait,

	Input:super::super::Table::Struct,

	Element:String,

	Kind:String,
) -> Option<Published> {

	All::Fn(Database, Input)
		.iter()
		.find(|Each| Each.Element == Element && Each.Kind == Kind)
		.cloned()
}

use super::*;
