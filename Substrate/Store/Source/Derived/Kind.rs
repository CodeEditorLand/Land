//! # LibraryStore::Derived::Kind: the closed set of derived Container subjects
//!
//! ## Contract
//!
//! - `DerivedKindEnum` MUST stay the closed set of derived Container subjects:
//!   `DecisionPolicy`, `StateAuthority`, `CrossLanguage`, `MainThreadProtocol`,
//!   `ConfigurationModel`, `FeatureGraph`, `KnowledgeDCEPlan`,
//!   `KnowledgeDCEState`, `ContributionGraphReport`, `ProvenanceLedger`,
//!   `IdentifierVocabulary`, `ContributionRegistry`, `ImplementationState`,
//!   `ReactorConformanceCertificate`, `GenerationRegistry`, `Protocol`,
//!   `Surface`, `Container`, `Process`, `SelfSolutionCertificate`,
//!   `AlembicFlow`, `AlembicBenchmarkReport`, `FunctionalityRegistry`,
//!   `TypeDescriptor`, `FeatureArea`, `FeatureCoverage` and `SourceInventory`.
//!   Each variant is the `Carrier::Kind` subject of one derived Container
//!   table.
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
pub enum DerivedKindEnum {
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

	/// Reactor conformance certificate rows: one summary row keyed `Report`
	/// and one row per recorded `(surface, family)` certificate keyed
	/// `Certificate/<Surface>\u{1f}<Family>`.
	ReactorConformanceCertificate,

	/// Generation registry rows (header, owners, generators, artifacts,
	/// findings, overlaps and splice allowlist) projected from the typed
	/// Maintain `Registry` tables for cross-Element consumers.
	GenerationRegistry,

	/// ExtHostRPC protocol rows (handler, method, dispatch, gap and summary
	/// rows) derived from the upstream `extHost.protocol.ts` fact and the
	/// typed protocol policy by `Maintain.Codegen.Protocol`.
	Protocol,

	/// Surface table rows (generated surface rows, authored override rows,
	/// Native handler rows and summary rows) derived from the upstream VS Code
	/// facts and the typed surface policy by `Maintain.Codegen.Surface`.
	Surface,

	/// Canonical Container rows (`Carrier::Container<SurfaceKind>`): one per
	/// typed VS Code surface member plus a measurement `Summary` row derived by
	/// `DeriveTransport::Transport::Project::SurfaceDescriptor` and emitted by
	/// `Maintain.Codegen.Transport`.
	Container,

	/// Canonical `Common::Surface::Schema::ProcessRow` rows derived by
	/// `DeriveTransport::Transport::Project::Process` and emitted by
	/// `Maintain.Codegen.Transport`.
	Process,

	/// Canonical self-solution certificate rows (descriptor/realized digests,
	/// fixed-point equivalence/stability, parity/conformance/certificate
	/// counts, coverage/fulfillment, absence counts, residual gaps, exactness
	/// and verification-pending) derived by `Derivation::SelfSolution` and
	/// published by Maintain.
	SelfSolutionCertificate,

	/// Canonical alembic flow rows (`AlembicFlow =
	/// Container<AlembicFlowSubject>`): one row per
	/// `Carrier::AlembicModel::Seed_Register()` flow keyed by `FlowID` (touched
	/// artifacts, canonical restatement, generalized reusable type/framework,
	/// typed reuse links, preservation witness, travel and genetic-distance
	/// ratios, consolidations, deletions, owner, follow-ups and
	/// canonical lifecycle state) projected and published by the Alembic
	/// register projection (`Maintain.Codegen.Alembic`).
	AlembicFlow,

	/// Canonical alembic benchmark report rows
	/// (`AlembicBenchmarkReport = Container<AlembicBenchmarkReportKind>`): the
	/// travel/genetic-distance/reuse ratios, consolidations, deletions,
	/// complete flag and `ContainerMeasure` inputs keyed by `ReportID`,
	/// projected and published by the Alembic register projection
	/// (`Maintain.Codegen.Alembic`).
	AlembicBenchmarkReport,

	/// Canonical FunctionalityRegistry rows (`Functionality =
	/// Container<FunctionalityKind>`): one row per registered functionality
	/// descriptor keyed by its ID and projected by `Maintain.Functionality`
	/// from `Carrier::FunctionalityModel`.
	FunctionalityRegistry,

	/// Canonical Ontology TypeDescriptor rows (`TypeDescriptor =
	/// Container<TypeDescriptorKind>`): one row per canonical type descriptor
	/// keyed by its `TypeID` (`NoticeID`), projected by
	/// `Store::Derived::Ontology` and emitted by `Maintain.Codegen.Transport`;
	/// `TypeRegistry` and `TypeGraph` are typed read models derived from these
	/// rows, never parallel tables.
	TypeDescriptor,

	/// Canonical feature taxonomy rows (`FeatureArea =
	/// Container<FeatureAreaKind>`): one row per upstream `FeatureArea` fact
	/// keyed by its `FeatureID` with the registry capability, owner class,
	/// disabled reason and evidence, derived and published by
	/// `Maintain.FeatureCoverage`.
	FeatureArea,

	/// Canonical feature coverage cells (`FeatureCoverage =
	/// Container<FeatureCoverageKind>`): one row per `(FeatureID, profile)`
	/// keyed `Feature/<FeatureID>@<Profile>` carrying the closed class
	/// (`Stock`/`NativeGlue`/`Disabled`/`Gap`), owner, capability, reason,
	/// verification and evidence, derived and published by
	/// `Maintain.FeatureCoverage`.
	FeatureCoverage,

	/// Derived source-inventory rows (files, module declarations, type
	/// declarations and tests) keyed `File/<Path>`, `Module/<Path>#<Name>`,
	/// `Declaration/<TypeID>` or `Test/<Path>#<Name>`; derived and published by
	/// `Maintain.SourceInventory`.
	SourceInventory,
}

/// Canonical Container subject alias: every variant is one derived Container
/// Kind.
pub type Subject = DerivedKindEnum;

impl DerivedKindEnum {
	/// The kind's stable table label.
	pub fn Name(&self) -> &'static str {
		match self {
			DerivedKindEnum::DecisionPolicy => "DecisionPolicy",

			DerivedKindEnum::StateAuthority => "StateAuthority",

			DerivedKindEnum::CrossLanguage => "CrossLanguage",

			DerivedKindEnum::MainThreadProtocol => "MainThreadProtocol",

			DerivedKindEnum::ConfigurationModel => "ConfigurationModel",

			DerivedKindEnum::FeatureGraph => "FeatureGraph",

			DerivedKindEnum::KnowledgeDCEPlan => "KnowledgeDCEPlan",

			DerivedKindEnum::KnowledgeDCEState => "KnowledgeDCEState",

			DerivedKindEnum::ContributionGraphReport => {
				"ContributionGraphReport"
			},

			DerivedKindEnum::ProvenanceLedger => "ProvenanceLedger",

			DerivedKindEnum::IdentifierVocabulary => "IdentifierVocabulary",

			DerivedKindEnum::ContributionRegistry => "ContributionRegistry",

			DerivedKindEnum::ImplementationState => "ImplementationState",

			DerivedKindEnum::ReactorConformanceCertificate => {
				"ReactorConformanceCertificate"
			},

			DerivedKindEnum::GenerationRegistry => "GenerationRegistry",

			DerivedKindEnum::Protocol => "Protocol",

			DerivedKindEnum::Surface => "Surface",

			DerivedKindEnum::Container => "Container",

			DerivedKindEnum::Process => "Process",

			DerivedKindEnum::SelfSolutionCertificate => {
				"SelfSolutionCertificate"
			},

			DerivedKindEnum::AlembicFlow => "AlembicFlow",

			DerivedKindEnum::AlembicBenchmarkReport => "AlembicBenchmarkReport",

			DerivedKindEnum::FunctionalityRegistry => "FunctionalityRegistry",

			DerivedKindEnum::TypeDescriptor => "TypeDescriptor",

			DerivedKindEnum::FeatureArea => "FeatureArea",

			DerivedKindEnum::FeatureCoverage => "FeatureCoverage",

			DerivedKindEnum::SourceInventory => "SourceInventory",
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
			DerivedKindEnum::DecisionPolicy => {
				Tabular::Storage::Table::Derived::DecisionPolicy::Const
			},

			DerivedKindEnum::StateAuthority => {
				Tabular::Storage::Table::Derived::StateAuthority::Const
			},

			DerivedKindEnum::CrossLanguage => {
				Tabular::Storage::Table::Derived::CrossLanguage::Const
			},

			DerivedKindEnum::MainThreadProtocol => {
				Tabular::Storage::Table::Derived::MainThreadProtocol::Const
			},

			DerivedKindEnum::ConfigurationModel => {
				Tabular::Storage::Table::Derived::ConfigurationModel::Const
			},

			DerivedKindEnum::FeatureGraph => {
				Tabular::Storage::Table::Derived::FeatureGraph::Const
			},

			DerivedKindEnum::KnowledgeDCEPlan => {
				Tabular::Storage::Table::Derived::KnowledgeDCEPlan::Const
			},

			DerivedKindEnum::KnowledgeDCEState => {
				Tabular::Storage::Table::Derived::KnowledgeDCEState::Const
			},

			DerivedKindEnum::ContributionGraphReport => {
				Tabular::Storage::Table::Derived::ContributionGraphReport::Const
			},

			DerivedKindEnum::ProvenanceLedger => {
				Tabular::Storage::Table::Derived::ProvenanceLedger::Const
			},

			DerivedKindEnum::IdentifierVocabulary => {
				Tabular::Storage::Table::Derived::IdentifierVocabulary::Const
			},

			DerivedKindEnum::ContributionRegistry => {
				Tabular::Storage::Table::Derived::ContributionRegistry::Const
			},

			DerivedKindEnum::ImplementationState => {
				Tabular::Storage::Table::Derived::ImplementationState::Const
			},

			DerivedKindEnum::ReactorConformanceCertificate => {
				Tabular::Storage::Table::Derived::ReactorConformanceCertificate::Const
			},

			DerivedKindEnum::GenerationRegistry => {
				Tabular::Storage::Table::Derived::GenerationRegistry::Const
			},

			DerivedKindEnum::Protocol => {
				Tabular::Storage::Table::Derived::Protocol::Const
			},

			DerivedKindEnum::Surface => {
				Tabular::Storage::Table::Derived::Surface::Const
			},

			DerivedKindEnum::Container => {
				Tabular::Storage::Table::Derived::Container::Const
			},

			DerivedKindEnum::Process => {
				Tabular::Storage::Table::Derived::Process::Const
			},

			DerivedKindEnum::SelfSolutionCertificate => {
				Tabular::Storage::Table::Derived::SelfSolutionCertificate::Const
			},

			DerivedKindEnum::AlembicFlow => {
				Tabular::Storage::Table::Derived::AlembicFlow::Const
			},

			DerivedKindEnum::AlembicBenchmarkReport => {
				Tabular::Storage::Table::Derived::AlembicBenchmarkReport::Const
			},

			DerivedKindEnum::FunctionalityRegistry => {
				Tabular::Storage::Table::Derived::FunctionalityRegistry::Const
			},

			DerivedKindEnum::TypeDescriptor => {
				Tabular::Storage::Table::Derived::TypeDescriptor::Const
			},

			DerivedKindEnum::FeatureArea => {
				Tabular::Storage::Table::Derived::FeatureArea::Const
			},

			DerivedKindEnum::FeatureCoverage => {
				Tabular::Storage::Table::Derived::FeatureCoverage::Const
			},

			DerivedKindEnum::SourceInventory => {
				Tabular::Storage::Table::Derived::SourceInventory::Const
			},
		}
	}
}

/// Every derived kind, in stable table order.
pub fn All() -> [DerivedKindEnum; 27] {
	[
		DerivedKindEnum::DecisionPolicy,
		DerivedKindEnum::StateAuthority,
		DerivedKindEnum::CrossLanguage,
		DerivedKindEnum::MainThreadProtocol,
		DerivedKindEnum::ConfigurationModel,
		DerivedKindEnum::FeatureGraph,
		DerivedKindEnum::KnowledgeDCEPlan,
		DerivedKindEnum::KnowledgeDCEState,
		DerivedKindEnum::ContributionGraphReport,
		DerivedKindEnum::ProvenanceLedger,
		DerivedKindEnum::IdentifierVocabulary,
		DerivedKindEnum::ContributionRegistry,
		DerivedKindEnum::ImplementationState,
		DerivedKindEnum::ReactorConformanceCertificate,
		DerivedKindEnum::GenerationRegistry,
		DerivedKindEnum::Protocol,
		DerivedKindEnum::Surface,
		DerivedKindEnum::Container,
		DerivedKindEnum::Process,
		DerivedKindEnum::SelfSolutionCertificate,
		DerivedKindEnum::AlembicFlow,
		DerivedKindEnum::AlembicBenchmarkReport,
		DerivedKindEnum::FunctionalityRegistry,
		DerivedKindEnum::TypeDescriptor,
		DerivedKindEnum::FeatureArea,
		DerivedKindEnum::FeatureCoverage,
		DerivedKindEnum::SourceInventory,
	]
}

use redb::TableDefinition;

use super::Schema;
