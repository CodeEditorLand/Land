//! # Tabular::Storage::Table::Derived::MainThreadProtocol: main-thread protocol rows

/// One main-thread protocol row, keyed by protocol method identity.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("DerivedMainThreadProtocol");

use redb::TableDefinition;
