//! # Tabular::Storage::Table::Upstream::FeatureArea: downstream-neutral upstream feature area rows

/// One upstream feature area row, keyed by feature area id.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("UpstreamFeatureArea");

use redb::TableDefinition;
