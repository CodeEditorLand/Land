//! # Tabular::Storage::Table::Host::Adapter::Host: Host

/// One host adapter a dispersion packs for: destination root and frontend dist.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Host");

use redb::TableDefinition;
