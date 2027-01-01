//! # Tabular::Storage::Table::Structure::Record::Source: Source

/// A source file: repository, path, digest and declaration span.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Source");

use redb::TableDefinition;
