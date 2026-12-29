//! # LibraryStore::Derived::Kind: the closed set of derived-knowledge tables
//!
//! ## Contract
//!
//! - `Enum` MUST stay the closed set of derived derivations: `DecisionPolicy`,
//!   `StateAuthority`, `CrossLanguage`, `MainThreadProtocol`,
//!   `ConfigurationModel`, `FeatureGraph`, `KnowledgeDCEPlan`,
//!   `KnowledgeDCEState`, `ContributionGraphReport`, `ProvenanceLedger` and
//!   `IdentifierVocabulary`, `ContributionRegistry`, `ImplementationState`,
//!   `WaterEmitState`, `ReactorConformanceCertificate` and
//!   `GenerationRegistry`.
//! - `Name`, `Schema` and `Table` MUST map each variant to its stable label,
//!   schema tag and redb table definition; `Schema` MUST render the tag from
//!   the `Derived::Schema` registry, so the declared version and the metadata
//!   tag cannot disagree.
//!
//! ## Limits
//!
//! - No rows, codec or store I/O; those live in the sibling modules.

/// One derived-knowledge table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Enum {
	/// RPC ownership and decision policy rows.
	DecisionPolicy,

	/// State-authority matrix rows.
	StateAuthority,

	/// Cross-language contract rows.
	CrossLanguage,

	/// Main-thread protocol rows.
	MainThreadProtocol,

	/// Configuration model rows.
	ConfigurationModel,

	/// Canonical feature graph nodes and edges (feature -> dependencies ->
	/// profiles -> capabilities -> gates -> projections).
	FeatureGraph,

	/// Knowledge-driven DCE plan rows (summary, profiles, variants, overlays).
	KnowledgeDCEPlan,

	/// Knowledge-driven DCE state rows (stage keys, digests, services cache).
	KnowledgeDCEState,

	/// Contribution graph report rows (counts, liveness, orphans, gates).
	ContributionGraphReport,

	/// Provenance manifest entries over the generation ledger.
	ProvenanceLedger,

	/// Store-backed VS Code identifier vocabulary rows (command, menu,
	/// keybinding, view, configuration, context and status-bar identifiers);
	/// the compile-time folded `LanguageID` enum is not stored.
	IdentifierVocabulary,

	/// Contribution registry rows (commands, menus, keybindings, when-clauses,
	/// configuration keys, views and activation events) projected from the
	/// contribution facts and the shared store; the runtime command gateway
	/// keeps only its folded routed/relay rows.
	ContributionRegistry,

	/// Implementation-state ledger rows (metadata, states, transitions,
	/// invariants, sources, module trees, counts, per-entity rows, missing ids,
	/// in-flight changes, candidates, verification and completed changes)
	/// derived by Maintain from the committed tables and facts.
	ImplementationState,

	/// Water Emit emitted-file state rows per generated Element tree
	/// (`<Tree>/<File>` -> tree and relative file path), the incremental
	/// stale-file cleanup state written by the Water Emit generators.
	WaterEmitState,

	/// Reactor conformance certificate rows: one summary row keyed `Report`
	/// and one row per recorded `(surface, family)` certificate keyed
	/// `Certificate/<Surface>\u{1f}<Family>`.
	ReactorConformanceCertificate,

	/// Generation registry rows (header, owners, generators, artifacts,
	/// findings, overlaps and splice allowlist) projected from the typed
	/// Maintain `Registry` tables for cross-Element consumers.
	GenerationRegistry,
}

impl Enum {
	/// The kind's stable table label.
	pub fn Name(&self) -> &'static str {
		match self {
			Enum::DecisionPolicy => "DecisionPolicy",

			Enum::StateAuthority => "StateAuthority",

			Enum::CrossLanguage => "CrossLanguage",

			Enum::MainThreadProtocol => "MainThreadProtocol",

			Enum::ConfigurationModel => "ConfigurationModel",

			Enum::FeatureGraph => "FeatureGraph",

			Enum::KnowledgeDCEPlan => "KnowledgeDCEPlan",

			Enum::KnowledgeDCEState => "KnowledgeDCEState",

			Enum::ContributionGraphReport => "ContributionGraphReport",

			Enum::ProvenanceLedger => "ProvenanceLedger",

			Enum::IdentifierVocabulary => "IdentifierVocabulary",

			Enum::ContributionRegistry => "ContributionRegistry",

			Enum::ImplementationState => "ImplementationState",

			Enum::WaterEmitState => "WaterEmitState",

			Enum::ReactorConformanceCertificate => {
				"ReactorConformanceCertificate"
			},

			Enum::GenerationRegistry => "GenerationRegistry",
		}
	}

	/// The kind's metadata schema tag.
	pub fn Schema(&self) -> String { Schema::For::Fn(*self).Tag() }

	/// The kind's declared schema version.
	pub fn Version(&self) -> u32 { Schema::For::Fn(*self).Version }

	/// The redb table definition that owns the kind's rows.
	pub fn Table(
		&self,
	) -> TableDefinition<'static, &'static str, &'static [u8]> {
		match self {
			Enum::DecisionPolicy => {
				Tabular::Storage::Table::Derived::DecisionPolicy::Const
			},

			Enum::StateAuthority => {
				Tabular::Storage::Table::Derived::StateAuthority::Const
			},

			Enum::CrossLanguage => {
				Tabular::Storage::Table::Derived::CrossLanguage::Const
			},

			Enum::MainThreadProtocol => {
				Tabular::Storage::Table::Derived::MainThreadProtocol::Const
			},

			Enum::ConfigurationModel => {
				Tabular::Storage::Table::Derived::ConfigurationModel::Const
			},

			Enum::FeatureGraph => {
				Tabular::Storage::Table::Derived::FeatureGraph::Const
			},

			Enum::KnowledgeDCEPlan => {
				Tabular::Storage::Table::Derived::KnowledgeDCEPlan::Const
			},

			Enum::KnowledgeDCEState => {
				Tabular::Storage::Table::Derived::KnowledgeDCEState::Const
			},

			Enum::ContributionGraphReport => {
				Tabular::Storage::Table::Derived::ContributionGraphReport::Const
			},

			Enum::ProvenanceLedger => {
				Tabular::Storage::Table::Derived::ProvenanceLedger::Const
			},

			Enum::IdentifierVocabulary => {
				Tabular::Storage::Table::Derived::IdentifierVocabulary::Const
			},

			Enum::ContributionRegistry => {
				Tabular::Storage::Table::Derived::ContributionRegistry::Const
			},

			Enum::ImplementationState => {
				Tabular::Storage::Table::Derived::ImplementationState::Const
			},

			Enum::WaterEmitState => {
				Tabular::Storage::Table::Derived::WaterEmitState::Const
			},

			Enum::ReactorConformanceCertificate => {
				Tabular::Storage::Table::Derived::ReactorConformanceCertificate::Const
			},

			Enum::GenerationRegistry => {
				Tabular::Storage::Table::Derived::GenerationRegistry::Const
			},
		}
	}
}

/// Every derived kind, in stable table order.
pub fn All() -> [Enum; 16] {
	[
		Enum::DecisionPolicy,
		Enum::StateAuthority,
		Enum::CrossLanguage,
		Enum::MainThreadProtocol,
		Enum::ConfigurationModel,
		Enum::FeatureGraph,
		Enum::KnowledgeDCEPlan,
		Enum::KnowledgeDCEState,
		Enum::ContributionGraphReport,
		Enum::ProvenanceLedger,
		Enum::IdentifierVocabulary,
		Enum::ContributionRegistry,
		Enum::ImplementationState,
		Enum::WaterEmitState,
		Enum::ReactorConformanceCertificate,
		Enum::GenerationRegistry,
	]
}

use redb::TableDefinition;

use super::Schema;
