//! # Tabular::Storage::Table::Structure::Record::Artefact: Artefact

/// An artefact an Element published: element, kind, address, digest, variant,
/// round.
///
/// Keyed by `Element/Kind`, so a consumer asks by name and a second publish
/// from the same element replaces the first rather than accumulating.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Artefact");

use redb::TableDefinition;
