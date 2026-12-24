//! # Tabular::Storage::Table::Model::Policy::Keybinding: Keybinding

use redb::TableDefinition;

/// One registered keybinding rule.
pub const Const:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Keybinding");
