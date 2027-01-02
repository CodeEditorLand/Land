//! # LibraryStore::Inventory::Query::Artefact::All: every artefact, in key order

/// Every artefact, in key order.
#[salsa::tracked]
pub fn Fn(
	Database: &dyn super::super::Database::Trait::QueryDatabase,

	Input: super::super::Table::QueryTable,
) -> Vec<Published> {
	let mut Row = Input.Artefacts(Database).clone();

	Row.sort_by(|A, B| (&A.Element, &A.Kind).cmp(&(&B.Element, &B.Kind)));

	Row
}

use super::*;
