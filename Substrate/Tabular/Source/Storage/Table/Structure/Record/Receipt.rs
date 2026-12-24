//! # Tabular::Storage::Table::Structure::Record::Receipt: Receipt

use redb::TableDefinition;

/// An attempt: result, provenance and evidence.
pub const Const:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Receipt");
