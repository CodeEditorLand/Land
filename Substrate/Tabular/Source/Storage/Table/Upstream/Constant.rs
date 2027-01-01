//! # Tabular::Storage::Table::Upstream::Constant: upstream exported constants reflected as rows

/// One reflected upstream string constant, keyed by name, family and origin.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("UpstreamConstant");

use redb::TableDefinition;
