//! # Tabular::Storage::Table::Model::Schema::Index: Index

use redb::TableDefinition;

/// One index declaration: table, name, columns, unique.
pub const Const:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Index");
