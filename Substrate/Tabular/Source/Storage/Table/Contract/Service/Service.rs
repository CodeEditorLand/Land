//! # Tabular::Storage::Table::Contract::Service::Service: Service

/// A substitutable service: decorator id, symbol, module, side, dependents.
///
/// The table's key **follows the derivation, not this comment**: each record's
/// `Resolution.Key` names the field the container actually resolves by, and
/// `Record::Service::Type::Key` reads the store key from it. If the mechanism
/// changes, the key changes with it - which is why a key change is a schema
/// major, never a reinterpretation of the values already stored.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Service");

use redb::TableDefinition;
