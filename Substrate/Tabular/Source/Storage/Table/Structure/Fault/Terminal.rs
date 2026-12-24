//! # Tabular::Storage::Table::Structure::Fault::Terminal: Terminal

use redb::TableDefinition;

/// One terminal state: owner, kind, trigger, code, cleanup, gate.
pub const Const:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Terminal");
