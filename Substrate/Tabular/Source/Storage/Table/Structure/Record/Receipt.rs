//! # Tabular::Storage::Table::Structure::Record::Receipt: Receipt

/// An attempt: result, provenance and evidence.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Receipt");

use redb::TableDefinition;
