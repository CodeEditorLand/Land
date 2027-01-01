//! # Tabular::Storage::Table::Foundation::Store::Lock: Lock

/// The sealed freeze set of one variant: id, variant, count, digest,
/// derivation.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Lock");

use redb::TableDefinition;
