//! # Tabular::Storage::Table::Host::Surface::Reading: Reading

/// One Recurse reading: proposal, placement, text and digest.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Reading");

use redb::TableDefinition;
