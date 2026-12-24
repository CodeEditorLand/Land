//! # Tabular::Storage::Table::Contract::Fact::Session: Session

use redb::TableDefinition;

/// One recorded Console session.
pub const Const:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Session");
