//! # Tabular::Storage::Table::Structure::Flow::Selection: Selection

use redb::TableDefinition;

/// The active composition and host: id, composition, host.
pub const Const:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Selection");
