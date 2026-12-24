//! # Tabular::Storage::Table::Structure::Fault::Key: Key

use redb::TableDefinition;

/// One derived key: family, id, source.
pub const Const:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Key");
