//! # Tabular::Storage::Table::Upstream::EffectClaimSnapshot: effect-claim parity snapshot rows

/// One effect-claim parity snapshot row, keyed by its stable metadata key.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("UpstreamEffectClaimSnapshot");

use redb::TableDefinition;
