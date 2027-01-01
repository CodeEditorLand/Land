//! # Tabular::Storage::Table::Structure::Fault::Diagnostic: Diagnostic

/// One diagnostic: check, subject, severity, message, digest.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Diagnostic");

use redb::TableDefinition;
