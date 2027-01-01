//! # Tabular::Storage::Table::Upstream::EffectClaim: effect claim rows

/// One effect claim row, keyed by domain, method and kind.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("UpstreamEffectClaim");

use redb::TableDefinition;
