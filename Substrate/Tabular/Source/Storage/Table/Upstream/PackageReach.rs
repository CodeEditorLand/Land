//! # Tabular::Storage::Table::Upstream::PackageReach: server package reach rows

/// One package reach row, keyed by package name.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("UpstreamPackageReach");

use redb::TableDefinition;
