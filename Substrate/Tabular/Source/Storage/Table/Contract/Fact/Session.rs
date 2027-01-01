//! # Tabular::Storage::Table::Contract::Fact::Session: Session

/// One recorded Console session.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Session");

use redb::TableDefinition;
