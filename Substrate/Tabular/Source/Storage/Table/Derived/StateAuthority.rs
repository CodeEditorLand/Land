//! # Tabular::Storage::Table::Derived::StateAuthority: state-authority matrix rows

/// One state-authority matrix row, keyed by domain identity.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("DerivedStateAuthority");

use redb::TableDefinition;
