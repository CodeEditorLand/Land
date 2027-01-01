//! # Tabular::Storage::Table::Host::Adapter::HostTemplate: HostTemplate

/// One host template: a host's implementation of a contract as a template.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("HostTemplate");

use redb::TableDefinition;
