//! # Tabular::Storage::Table::Foundation::Store::View: View

/// A read-only derived declaration: id, element, reads, output, derivation.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("View");

use redb::TableDefinition;
