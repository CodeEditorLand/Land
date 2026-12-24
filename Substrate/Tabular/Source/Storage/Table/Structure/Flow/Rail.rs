//! # Tabular::Storage::Table::Structure::Flow::Rail: Rail

use redb::TableDefinition;

/// One rail stop: id, state, seq, digest.
pub const Const:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Rail");
