//! # Tabular::Storage::Table::Model::Policy::Policy: Policy

/// The authored dependency policy, recorded as one fact row.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Policy");

use redb::TableDefinition;
