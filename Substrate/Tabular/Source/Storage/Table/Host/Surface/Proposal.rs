//! # Tabular::Storage::Table::Host::Surface::Proposal: Proposal

/// One feature proposal: id, title, intent, owner, status, text and digest.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Proposal");

use redb::TableDefinition;
