//! # Tabular::Storage::Table::Structure::Fault::Check: Check

use redb::TableDefinition;

/// One registered check: id, subject, reads, severity, message.
pub const Const:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Check");
