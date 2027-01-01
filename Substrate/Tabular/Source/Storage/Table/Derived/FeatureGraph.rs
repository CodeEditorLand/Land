//! # Tabular::Storage::Table::Derived::FeatureGraph: canonical feature graph rows

/// One typed node or edge row of the canonical feature graph, keyed by its
/// stable `Node/<Kind>/<ID>` or `Edge/<Kind>/<From>/<To>` identity.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("DerivedFeatureGraph");

use redb::TableDefinition;
