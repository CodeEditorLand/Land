//! # Tabular::Storage::Table::Foundation::Store::Freeze: Freeze

/// A constant frozen for a build variant: id, variant, kind, target, key,
/// value, digest, derivation.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Freeze");

use redb::TableDefinition;
