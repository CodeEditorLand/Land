//! # Tabular::Storage::Table::Host::Adapter::Host_Substitution: Host_Substitution

use redb::TableDefinition;

/// One host substitution: a reversible host swap with its verification.
pub const Const:TableDefinition<
	'static,
	&'static str,
	&'static [u8],
> = TableDefinition::new("Host_Substitution");
