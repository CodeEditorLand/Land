//! # Tabular::Storage::Table::Foundation::Store::Freeze: Freeze

use redb::TableDefinition;

/// A constant frozen for a build variant: id, variant, kind, target, key,
/// value, digest, derivation.
pub const Const:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Freeze");
