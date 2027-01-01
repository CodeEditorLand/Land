//! # Tabular::Storage::Table::Derived::ContributionGraphReport: contribution graph report rows

/// One typed row of the contribution graph report, keyed by its report section
/// and identity (`Report`, `Liveness/<Profile>`, `Orphan/<Kind>/<ID>`,
/// `PruneCandidate/<Kind>/<ID>`, `Gate/<Kind>`, `Finding/<Code>/<Index>`,
/// `Input/<Path>`).
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("DerivedContributionGraphReport");

use redb::TableDefinition;
