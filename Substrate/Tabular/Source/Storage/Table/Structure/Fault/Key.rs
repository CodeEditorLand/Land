//! # Tabular::Storage::Table::Structure::Fault::Key: Key

/// One derived key: family, id, source.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Key");

use redb::TableDefinition;
