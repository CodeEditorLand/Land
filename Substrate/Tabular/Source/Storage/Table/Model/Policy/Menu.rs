//! # Tabular::Storage::Table::Model::Policy::Menu: Menu

/// One registered menu item.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Menu");

use redb::TableDefinition;
