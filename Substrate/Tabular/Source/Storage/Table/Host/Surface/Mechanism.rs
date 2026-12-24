//! # Tabular::Storage::Table::Host::Surface::Mechanism: Mechanism

use redb::TableDefinition;

/// One surface mechanism the inventory enumerates: plane, collector, status.
pub const Const:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Mechanism");
