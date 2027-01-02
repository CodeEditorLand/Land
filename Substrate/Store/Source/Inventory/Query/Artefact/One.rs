//! # LibraryStore::Inventory::Query::Artefact::One: one artefact by element and kind

/// One artefact by element and kind.
#[salsa::tracked]
pub fn Fn(
	Database: &dyn super::super::Database::Trait::QueryDatabase,

	Input: super::super::Table::QueryTable,

	Element: String,

	Kind: String,
) -> Option<Published> {
	All::Fn(Database, Input)
		.iter()
		.find(|Each| Each.Element == Element && Each.Kind == Kind)
		.cloned()
}

use super::*;
