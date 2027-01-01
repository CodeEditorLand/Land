//! # Tabular::Storage::Table::Structure::Flow::Rail: Rail

/// One rail stop: id, state, seq, digest.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Rail");

use redb::TableDefinition;
