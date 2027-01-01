//! # Tabular::Storage::Table::Structure::Record::Claim: Claim

/// A subscription: an Element naming the artefact it needs before it can run.
///
/// Keyed by `Element/From/Kind`, so re-declaring the same need replaces it and
/// two different needs for one kind from different producers can coexist.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Claim");

use redb::TableDefinition;
