//! # Tabular::Storage::Table::Foundation::Identity::Clock: Clock

/// The automaton's clock: which round ran, over which input, to which state.
///
/// Keyed by the constant `ClockKey`, because there is exactly one clock per
/// store: a second one would be a second answer to "what round is it".
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Clock");

use redb::TableDefinition;
