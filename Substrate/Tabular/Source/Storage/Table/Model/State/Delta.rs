//! # Tabular::Storage::Table::Model::State::Delta: Delta

/// One edit step: state, version from/to, changes, digests, dirty flags.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Delta");

use redb::TableDefinition;
