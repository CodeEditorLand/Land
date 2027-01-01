//! # Tabular::Storage::Table::Derived::ProvenanceLedger: provenance manifest rows

/// One typed entry of the provenance manifest over the generation ledger,
/// keyed by `Generator/<ID>` or `Artifact/<ID>`.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("DerivedProvenanceLedger");

use redb::TableDefinition;
