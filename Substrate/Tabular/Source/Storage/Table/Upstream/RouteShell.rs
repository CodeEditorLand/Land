//! # Tabular::Storage::Table::Upstream::RouteShell: Sky shell table rows

/// One route shell row, keyed by shell variant.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("UpstreamRouteShell");

use redb::TableDefinition;
