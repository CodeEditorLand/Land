//! # Tabular::Storage::Table::Derived::DecisionPolicy: RPC ownership decision rows

/// One RPC ownership decision row, keyed by method identity.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("DerivedDecisionPolicy");

use redb::TableDefinition;
