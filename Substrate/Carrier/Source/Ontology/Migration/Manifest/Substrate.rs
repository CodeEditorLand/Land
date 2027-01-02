//! # Carrier::Ontology::Migration::Manifest::Substrate: Substrate (Hosted/Reactor/Store/Tabular/Fact and other Substrates) declaration shard
//!
//! ## Contract
//!
//! - Static authored migration rows for first-party type declarations owned by
//!   Substrate (Hosted/Reactor/Store/Tabular/Fact and other Substrates).
//! - Rows are typed `CuratedEntry` values referencing classification groups
//!   in `Classification::GROUPS`.
//!
//! ## Limits
//!
//! - Data only; registry/validation live in Registry/Validation.
use super::super::CuratedEntry;

pub static CURATED: &[CuratedEntry::Struct] = &[
	CuratedEntry::Struct {
		ID: "Composite::Carrier::MaterialBody::Struct",

		CanonicalName: "CarrierMaterialBody",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composite::Carrier::MaterialRow",

		CanonicalName: "MaterialRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composite::Carrier::CoordinateBody::Struct",

		CanonicalName: "CarrierCoordinateBody",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composite::Carrier::CoordinateRow",

		CanonicalName: "CoordinateRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composite::Carrier::ProposalBody::Struct",

		CanonicalName: "CarrierProposalBody",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composite::Carrier::ProposalRow",

		CanonicalName: "ProposalRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composite::Carrier::AtlasNodeBody::Struct",

		CanonicalName: "CarrierAtlasNodeBody",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composite::Carrier::AtlasNodeRow",

		CanonicalName: "AtlasNodeRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composite::Foundation::Coordinate::Coordinate::Struct",

		CanonicalName: "CoordinateCoordinate",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composite::Foundation::Delta::Delta::Enum",

		CanonicalName: "DeltaDelta",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composite::Foundation::Native::Contract::Clock::Trait",

		CanonicalName: "ContractClock",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composite::Foundation::Native::Contract::Environment::Trait",

		CanonicalName: "ContractEnvironment",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composite::Foundation::Native::Contract::Storage::Trait",

		CanonicalName: "ContractStorage",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composite::Foundation::Native::Double::Empty_Environment::Struct",

		CanonicalName: "DoubleEmpty_Environment",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Environment_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composite::Foundation::Native::Double::Fixed_Clock::Struct",

		CanonicalName: "DoubleFixed_Clock",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composite::Foundation::Seal::Digest::Type",

		CanonicalName: "SealDigest",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Property_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composite::Material::Assembly::Struct",

		CanonicalName: "MaterialAssembly",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composite::Material::Material::Struct",

		CanonicalName: "MaterialMaterial",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composite::Material::Provider::Empty::Struct",

		CanonicalName: "ProviderEmpty",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composite::Material::Provider::Provider::Struct",

		CanonicalName: "ProviderProvider",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composite::Material::Provider::Qualification::Struct",

		CanonicalName: "ProviderQualification",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composite::Material::Provider::Value_Provider::Trait",

		CanonicalName: "ProviderValue_Provider",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composite::Structure::Atlas::Atlas::Struct",

		CanonicalName: "AtlasAtlas",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composite::Structure::Atlas::Node::Struct",

		CanonicalName: "AtlasNode",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composite::Structure::Level::Level::Enum",

		CanonicalName: "LevelLevelEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composite::Structure::Proposal::Proposal::Struct",

		CanonicalName: "ProposalProposal",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composite::Vocabulary::Catalogue::Division::Enum",

		CanonicalName: "CatalogueDivision",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composite::Vocabulary::Dialect::Dialect::Struct",

		CanonicalName: "DialectDialect",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composite::Vocabulary::Export::Export::Struct",

		CanonicalName: "ExportExport",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composite::Vocabulary::Predicate::Compose::All::Struct",

		CanonicalName: "ComposeAll",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composite::Vocabulary::Predicate::Compose::Any::Struct",

		CanonicalName: "ComposeAny",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composite::Vocabulary::Predicate::Compose::Not::Struct",

		CanonicalName: "ComposeNot",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composite::Vocabulary::Predicate::Contract::Predicate::Trait",

		CanonicalName: "ContractPredicateTrait",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composite::Vocabulary::Predicate::Match::Contains::Struct",

		CanonicalName: "MatchContains",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composite::Vocabulary::Predicate::Match::Equals::Struct",

		CanonicalName: "MatchEquals",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composite::Vocabulary::Predicate::Match::Prefix::Struct",

		CanonicalName: "MatchPrefix",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composite::Vocabulary::Predicate::Match::Suffix::Struct",

		CanonicalName: "MatchSuffix",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composite::Vocabulary::Version::Version::Struct",

		CanonicalName: "VersionVersion",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Property_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Compositional::Build::Build::Struct",

		CanonicalName: "BuildBuild",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Compositional::Carrier::GraphNodeBody::Struct",

		CanonicalName: "CarrierGraphNodeBody",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Compositional::Carrier::GraphNodeRow",

		CanonicalName: "GraphNodeRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Compositional::Carrier::GraphConnectionBody::Struct",

		CanonicalName: "CarrierGraphConnectionBody",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Compositional::Carrier::GraphConnectionRow",

		CanonicalName: "GraphConnectionRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Compositional::Carrier::GraphCellBody::Struct",

		CanonicalName: "CarrierGraphCellBody",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Compositional::Carrier::GraphCellRow",

		CanonicalName: "GraphCellRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Compositional::Carrier::GraphPortBody::Struct",

		CanonicalName: "CarrierGraphPortBody",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Compositional::Carrier::GraphPortRow",

		CanonicalName: "GraphPortRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Compositional::Carrier::GraphAttributeBody::Struct",

		CanonicalName: "CarrierGraphAttributeBody",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Compositional::Carrier::GraphAttributeRow",

		CanonicalName: "GraphAttributeRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Compositional::Carrier::GraphConnectiveBody::Struct",

		CanonicalName: "CarrierGraphConnectiveBody",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Compositional::Carrier::GraphConnectiveRow",

		CanonicalName: "GraphConnectiveRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Compositional::Cfg::Cfg::Struct",

		CanonicalName: "CfgCfg",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Compositional::Graph::Structure::Attribute::Struct",

		CanonicalName: "Struct",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Compositional::Graph::Structure::Cell::Struct",

		CanonicalName: "Struct",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Compositional::Graph::Structure::Connection::Struct",

		CanonicalName: "Struct",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Compositional::Graph::Structure::Connective::Struct",

		CanonicalName: "Struct",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Compositional::Graph::Structure::Attribute::Body",

		CanonicalName: "Body",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Compositional::Graph::Structure::Cell::Body",

		CanonicalName: "Body",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Compositional::Graph::Structure::Connection::Body",

		CanonicalName: "Body",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Compositional::Graph::Structure::Connective::Body",

		CanonicalName: "Body",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Compositional::Graph::Structure::Port::Struct",

		CanonicalName: "Struct",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Compositional::Graph::Structure::Port::Body",

		CanonicalName: "Body",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Compositional::Graph::Structure::Fold_Error::Enum",

		CanonicalName: "StructureFold_Error",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Compositional::Graph::Vocabulary::Digest::Type",

		CanonicalName: "VocabularyDigest",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Compositional::Graph::Vocabulary::Edge::Enum",

		CanonicalName: "VocabularyEdge",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Compositional::Graph::Vocabulary::Node::Struct",

		CanonicalName: "Struct",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Compositional::Graph::Vocabulary::Node::Body",

		CanonicalName: "Body",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Compositional::Graph::Vocabulary::Port_Direction::Enum",

		CanonicalName: "VocabularyPort_Direction",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Compositional::Graph::Vocabulary::Port_Kind::Enum",

		CanonicalName: "VocabularyPort_Kind",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Console::Carrier::TelemetrySpanBody::Struct",

		CanonicalName: "CarrierTelemetrySpanBody",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Console::Carrier::TelemetrySpanRow",

		CanonicalName: "TelemetrySpanRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Console::Carrier::TelemetryEventBody::Struct",

		CanonicalName: "CarrierTelemetryEventBody",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Console::Carrier::TelemetryEventRow",

		CanonicalName: "TelemetryEventRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Console::Carrier::TelemetryMetricBody::Struct",

		CanonicalName: "CarrierTelemetryMetricBody",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Console::Carrier::TelemetryMetricRow",

		CanonicalName: "TelemetryMetricRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Console::DevLog::State::DedupState::Struct",

		CanonicalName: "StateDedupState",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Constructive::Carrier::RequirementBody::Struct",

		CanonicalName: "DeclarationSpec",

		NewPath: None,

		Classification: "Removed_CarrierBody",

		Dependencies: &["DeclarationSpec", "RequirementKind"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Constructive::Carrier::RequirementRow",

		CanonicalName: "RequirementRow",

		NewPath: None,

		Classification: "Mapped_CanonicalAlias_Container",

		Dependencies: &["RequirementRow"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Constructive::Registry::Contract::Registry_Render::Type",

		CanonicalName: "ContractRegistry_Render",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Constructive::Registry::Contract::Registry_Spec::Type",

		CanonicalName: "ContractRegistry_Spec",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Constructive::Registry::Fixpoint::Settle::Tests::Temp",

		CanonicalName: "Temp",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Constructive::Requirement::Binary::Tests::Fixture",

		CanonicalName: "Fixture",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Constructive::Requirement::Declaration::Spec::Struct",

		CanonicalName: "DeclarationSpec",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Constructive::Test::Binary::Support::Fixture::Struct",

		CanonicalName: "SupportFixtureRow",

		NewPath: None,

		Classification: "Test_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Eliminate::Carrier::OptionsBody::Struct",

		CanonicalName: "ContractOptionsRow",

		NewPath: None,

		Classification: "Removed_CarrierBody",

		Dependencies: &["ContractOptionsRow", "OptionsKind"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Eliminate::Carrier::OptionsRow",

		CanonicalName: "ContractOptionsRow",

		NewPath: None,

		Classification: "Mapped_CanonicalAlias_Container",

		Dependencies: &["ContractOptionsRow"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Eliminate::Carrier::FailureBody::Struct",

		CanonicalName: "CarrierFailureBody",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Eliminate::Carrier::FailureRow",

		CanonicalName: "FailureRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Eliminate::Contract::Error::Enum",

		CanonicalName: "ContractErrorEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Eliminate::Contract::Language::Enum",

		CanonicalName: "ContractLanguage",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Eliminate::Contract::Options::Struct",

		CanonicalName: "ContractOptionsRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Eliminate::Contract::Result::Type",

		CanonicalName: "ContractResultType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Eliminate::Stage::Emit::Batch::Tests::Temp",

		CanonicalName: "Temp",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Eliminate::Stage::Emit::Cache::Context",

		CanonicalName: "Context",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Context",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Eliminate::Stage::Emit::Cache::Key",

		CanonicalName: "Key",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Eliminate::Stage::Emit::Cache::Payload",

		CanonicalName: "Payload",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Eliminate::Stage::Emit::Cache::Entry",

		CanonicalName: "Entry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Eliminate::Stage::Emit::Cache::Plan",

		CanonicalName: "Plan",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Eliminate::Stage::Emit::Cache::Decision",

		CanonicalName: "Decision",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Eliminate::Stage::TypeScript::Analysis::Counter::Struct",

		CanonicalName: "AnalysisCounter",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Eliminate::Stage::TypeScript::Analysis::FreeNames::Collector",

		CanonicalName: "Collector",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Eliminate::Stage::TypeScript::Analysis::Hazards::Struct",

		CanonicalName: "AnalysisHazards",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Eliminate::Stage::TypeScript::Analysis::Scan::Struct",

		CanonicalName: "AnalysisScan",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Eliminate::Stage::TypeScript::Function::Forbidden::Finder",

		CanonicalName: "Finder",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Eliminate::Stage::TypeScript::Function::FreeBody::Collector",

		CanonicalName: "Collector",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Eliminate::Stage::TypeScript::Validator::Type",

		CanonicalName: "TypeScriptValidator",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Eliminate::Transform::Analyze::Count::ExprCounter::Struct",

		CanonicalName: "CountExprCounter",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Eliminate::Transform::Analyze::Count::Pat_Binds::Finder",

		CanonicalName: "Finder",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Eliminate::Transform::Analyze::Live::Before::BeforeIdentifiers::Struct",

		CanonicalName: "BeforeBeforeIdentifiers",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Eliminate::Transform::Analyze::Live::Collect::FreeIdentifierCollector::Struct",

		CanonicalName: "CollectFreeIdentifierCollector",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Eliminate::Transform::Analyze::Live::Move::MoveDetector::Struct",

		CanonicalName: "MoveMoveDetector",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Eliminate::Transform::Analyze::Safe::Check::FreeNames::Struct",

		CanonicalName: "CheckFreeNames",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Eliminate::Transform::Analyze::Safe::Check::MentionCheck::Struct",

		CanonicalName: "CheckMentionCheck",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Eliminate::Transform::Analyze::Safe::Check::Mentions::Walker",

		CanonicalName: "Walker",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Eliminate::Transform::Analyze::Safe::Check::QuietCheck::Struct",

		CanonicalName: "CheckQuietCheck",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Eliminate::Transform::Analyze::Safe::Measure::EffectDetector::Struct",

		CanonicalName: "MeasureEffectDetector",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Eliminate::Transform::Analyze::Safe::Measure::NodeCounter::Struct",

		CanonicalName: "MeasureNodeCounter",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Eliminate::Transform::Analyze::Safe::Measure::UnsafeDetector::Struct",

		CanonicalName: "MeasureUnsafeDetector",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Eliminate::Transform::Analyze::Splice::Support::Await::AwaitCheck::Struct",

		CanonicalName: "AwaitAwaitCheck",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Eliminate::Transform::Analyze::Splice::Support::Await::AwaitFinder::Struct",

		CanonicalName: "AwaitAwaitFinder",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Eliminate::Transform::Analyze::Splice::Support::Effect::Before::Struct",

		CanonicalName: "EffectBefore",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Eliminate::Transform::Analyze::Splice::Support::Effect::Effects::Struct",

		CanonicalName: "EffectEffects",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Eliminate::Transform::Apply::PreservePass::Locator::Struct",

		CanonicalName: "PreservePassLocator",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Eliminate::Transform::Apply::PreservePass::Struct::Struct",

		CanonicalName: "ApplyPreservePass",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Eliminate::Transform::Apply::Rewrite::Replacer::Struct",

		CanonicalName: "RewriteReplacer",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Eliminate::Transform::Apply::Rewrite::Struct::Struct",

		CanonicalName: "ApplyRewrite",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Transformation_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Eliminate::Transform::Apply::Rewrite::Substitutor::Struct",

		CanonicalName: "RewriteSubstitutor",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Eliminate::Transform::Decide::Candidate::Struct",

		CanonicalName: "DecideCandidate",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Eliminate::Transform::Decide::Eligible::Struct",

		CanonicalName: "DecideEligible",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Eliminate::Transform::Locate::Edit::Struct",

		CanonicalName: "LocateEdit",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Eliminate::Transform::Locate::Find::Struct_Finder::Struct",

		CanonicalName: "FindStruct_Finder",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Eliminate::Transform::Locate::Find::Struct",

		CanonicalName: "LocateFind",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Eliminate::Test::Integration::Support::CompileSupport::ScratchDir::Struct",

		CanonicalName: "ScratchDirectory",

		NewPath: None,

		Classification: "Test_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Evidential::Record::Row::RecordFields::Struct",

		CanonicalName: "RowRecordFields",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Evidential::Record::Row::Row",

		CanonicalName: "Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Evidential::Record::Word::Enum::Enum",

		CanonicalName: "RecordWord",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Fact::ServiceBody",

		CanonicalName: "ServiceBody",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Lexeme::Local::Request::Struct",

		CanonicalName: "LocalRequestRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Lexeme::Test::Support::Rng::Struct",

		CanonicalName: "SupportRng",

		NewPath: None,

		Classification: "Test_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Factory::Carrier::DeclarationBody::Struct",

		CanonicalName: "FactoryDeclaration",

		NewPath: None,

		Classification: "Removed_CarrierBody",

		Dependencies: &["FactoryDeclaration", "DeclarationKind"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Factory::Carrier::DeclarationRow",

		CanonicalName: "FactoryDeclaration",

		NewPath: None,

		Classification: "Mapped_CanonicalAlias_Container",

		Dependencies: &["FactoryDeclaration"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Factory::Declaration::Binding::Struct",

		CanonicalName: "DeclarationBinding",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Link_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Factory::Declaration::ErrorDeclaration::Struct",

		CanonicalName: "DeclarationErrorDeclaration",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Declaration_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Factory::Declaration::Struct",

		CanonicalName: "FactoryDeclaration",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Declaration_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Factory::Provider::Empty::Struct",

		CanonicalName: "ProviderEmpty",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Factory::Provider::Provider::Trait",

		CanonicalName: "ProviderProvider",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Factory::Report::Manifest::Struct",

		CanonicalName: "ReportManifest",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Factory::Report::Record::Struct",

		CanonicalName: "Row",

		NewPath: None,

		Classification: "Mapped_CanonicalAlias_Container",

		Dependencies: &["Row", "RecordKind"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Factory::Tree::Summary::Struct",

		CanonicalName: "TreeSummaryRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Test::Support::Defaults::Struct",

		CanonicalName: "SupportDefaults",

		NewPath: None,

		Classification: "Test_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Test::Support::Flags::Struct",

		CanonicalName: "SupportFlags",

		NewPath: None,

		Classification: "Test_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Authorization::ProfileCapability",

		CanonicalName: "ProfileCapability",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Authorization::Policy",

		CanonicalName: "Policy",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Authorization::Requirement",

		CanonicalName: "Requirement",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Authorization::UserConsent",

		CanonicalName: "UserConsent",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Authorization::SignatureTrust",

		CanonicalName: "SignatureTrust",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Authorization::ContentSecurityPolicy",

		CanonicalName: "ContentSecurityPolicy",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Authorization::WorkspaceSupport",

		CanonicalName: "WorkspaceSupport",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Authorization::PromptReason",

		CanonicalName: "PromptReason",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Authorization::DenyReason",

		CanonicalName: "DenyReason",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Authorization::Decision",

		CanonicalName: "Decision",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Authorization::Audit",

		CanonicalName: "Audit",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Authorization::Outcome",

		CanonicalName: "Outcome",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Authorization::ManifestFacts",

		CanonicalName: "ManifestFacts",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Authorization::Verdict",

		CanonicalName: "Verdict",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Backoff::Policy::OperationClass",

		CanonicalName: "OperationClass",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Backoff::Policy::Operation_Class",

		CanonicalName: "Operation_Class",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Backoff::Policy::Class_Ceiling",

		CanonicalName: "Class_Ceiling",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Backoff::Policy::Policy",

		CanonicalName: "Policy",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Backoff::Policy::Counters",

		CanonicalName: "Counters",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Backoff::Policy::AttemptOutcome",

		CanonicalName: "AttemptOutcome",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Backoff::Policy::Settlement",

		CanonicalName: "Settlement",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Backoff::Policy::Decision",

		CanonicalName: "Decision",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Backoff::Policy::Governor",

		CanonicalName: "Governor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Boundary::Descriptor::BoundaryDescriptor",

		CanonicalName: "BoundaryDescriptor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Boundary::Descriptor::BoundaryNotice",

		CanonicalName: "BoundaryNotice",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Boundary::Error::ErrorCode",

		CanonicalName: "ErrorCode",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Boundary::Error::BoundaryError",

		CanonicalName: "BoundaryError",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Boundary::Limit::UnknownFieldPolicy",

		CanonicalName: "UnknownFieldPolicy",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Boundary::Limit::BoundaryLimit",

		CanonicalName: "BoundaryLimit",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Boundary::Scan::Hit",

		CanonicalName: "Hit",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Cache::Bounded::Struct",

		CanonicalName: "CacheBounded",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Cache::Collect::Content",

		CanonicalName: "Content",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Cache::Collect::Report",

		CanonicalName: "Report",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Cache::Collect::Options",

		CanonicalName: "Options",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Cache::Entry::Entry",

		CanonicalName: "Entry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Cache::Key::Key",

		CanonicalName: "Key",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Cache::Layout::Kind",

		CanonicalName: "Kind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Cache::Lease::Guard",

		CanonicalName: "Guard",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Cache::Limits::Limits::Limits",

		CanonicalName: "Limits",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Cache::Lock::Lock",

		CanonicalName: "Lock",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Cache::Manager::Read",

		CanonicalName: "Read",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Cache::Manager::Evict",

		CanonicalName: "Evict",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Cache::Manager::Manager",

		CanonicalName: "Manager",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Cache::Manager::Inner",

		CanonicalName: "Inner",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Cache::Manager::Candidate",

		CanonicalName: "Candidate",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Cache::Metadata::Last",

		CanonicalName: "Last",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Cache::Metadata::Struct",

		CanonicalName: "CacheMetadata",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Cache::Metrics::Compaction_Verdict",

		CanonicalName: "Compaction_Verdict",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Cache::Metrics::Counters",

		CanonicalName: "Counters",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Cache::Metrics::Snapshot",

		CanonicalName: "Snapshot",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Cache::Metrics::Shard_Counters",

		CanonicalName: "Shard_Counters",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Cache::Metrics::Shard_Snapshot",

		CanonicalName: "Shard_Snapshot",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Cache::Object::Swept",

		CanonicalName: "Swept",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Cache::Policy::Retention",

		CanonicalName: "Retention",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Cache::Policy::Struct",

		CanonicalName: "CachePolicyRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Constraint_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Cache::Stats::Counters",

		CanonicalName: "Counters",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Cache::Stats::Snapshot",

		CanonicalName: "Snapshot",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Cache::Usage::Struct",

		CanonicalName: "CacheUsageRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Certificate::DigestRow",

		CanonicalName: "DigestRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Certificate::Stage",

		CanonicalName: "Stage",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Certificate::Invariant",

		CanonicalName: "Invariant",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Certificate::Problem",

		CanonicalName: "Problem",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Certificate::Authority",

		CanonicalName: "Authority",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Certificate::Task",

		CanonicalName: "Task",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Certificate::Current_Row",

		CanonicalName: "Current_Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Certificate::Test::Temp",

		CanonicalName: "Temp",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Coverage::Error::Enum",

		CanonicalName: "CoverageErrorEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Debounce::Arm::Arm",

		CanonicalName: "Arm",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Debounce::Coalescer::Entry",

		CanonicalName: "Entry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Debounce::Coalescer::Coalescer",

		CanonicalName: "Coalescer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Debounce::Dispose_Outcome::Dispose_Outcome",

		CanonicalName: "Dispose_Outcome",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Debounce::Options::Options",

		CanonicalName: "Options",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Debounce::Stats::Stats",

		CanonicalName: "Stats",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Debounce::Submit_Outcome::Submit_Outcome",

		CanonicalName: "Submit_Outcome",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Debounce::Tick_Outcome::Tick_Outcome",

		CanonicalName: "Tick_Outcome",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Debounce::Timer::Timer",

		CanonicalName: "Timer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Derivation::Drift::Kind",

		CanonicalName: "Kind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Derivation::Drift::Finding",

		CanonicalName: "Finding",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Derivation::Drift::State",

		CanonicalName: "State",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Derivation::Drift::ArtifactState",

		CanonicalName: "ArtifactState",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Derivation::Drift::RowSet",

		CanonicalName: "RowSet",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Derivation::Drift::Declaration",

		CanonicalName: "Declaration",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Declaration",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Derivation::Drift::Report",

		CanonicalName: "Report",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Derivation::Drift::Certificate_Outcome_Cache",

		CanonicalName: "Certificate_Outcome_Cache",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Derivation::Drift::Test::Memory_Cache",

		CanonicalName: "Memory_Cache",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Derivation::Incremental::Mode",

		CanonicalName: "Mode",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Derivation::Incremental::Policy",

		CanonicalName: "Policy",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Derivation::Incremental::Machine_Scope",

		CanonicalName: "Machine_Scope",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Scope",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Derivation::Incremental::Part",

		CanonicalName: "Part",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Derivation::Incremental::Stamp",

		CanonicalName: "Stamp",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Derivation::Incremental::File_Basic_Info",

		CanonicalName: "File_Basic_Info",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Derivation::Incremental::File_Time",

		CanonicalName: "File_Time",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Derivation::Incremental::By_Handle_File_Information",

		CanonicalName: "By_Handle_File_Information",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Information",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Derivation::Incremental::Digest_Record",

		CanonicalName: "Digest_Record",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Derivation::Incremental::Digest_Memo",

		CanonicalName: "Digest_Memo",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Derivation::Incremental::Digest_State",

		CanonicalName: "Digest_State",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Derivation::Incremental::Key_Record",

		CanonicalName: "Key_Record",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Derivation::Incremental::Map_Outcome",

		CanonicalName: "Map_Outcome",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Derivation::Key",

		CanonicalName: "Key",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Derivation::ErrorKind",

		CanonicalName: "ErrorKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Derivation::Error",

		CanonicalName: "Error",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Derivation::Fingerprint",

		CanonicalName: "Fingerprint",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Derivation::Severity",

		CanonicalName: "Severity",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Derivation::Finding",

		CanonicalName: "Finding",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Derivation::Dependency",

		CanonicalName: "Dependency",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Derivation::Certificate",

		CanonicalName: "Certificate",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Derivation::Artifact",

		CanonicalName: "Artifact",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Derivation::Cache",

		CanonicalName: "Cache",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Derivation::Stats",

		CanonicalName: "Stats",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Derivation::Outcome",

		CanonicalName: "Outcome",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Derivation::Emitted",

		CanonicalName: "Emitted",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Derivation::Emission",

		CanonicalName: "Emission",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Derivation::Domain",

		CanonicalName: "Domain",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Derivation::Store",

		CanonicalName: "Store",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Derivation::FileStore",

		CanonicalName: "FileStore",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Derivation::MemoEntry",

		CanonicalName: "MemoEntry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Derivation::Record",

		CanonicalName: "Record",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Derivation::Prelude",

		CanonicalName: "Prelude",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Derivation::Machine",

		CanonicalName: "Machine",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Derivation::Context",

		CanonicalName: "Context",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Context",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Diagnostic::Log::Sink",

		CanonicalName: "Sink",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Diagnostic::MessageCatalog::Family",

		CanonicalName: "Family",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Diagnostic::MessageCatalog::Field_Kind",

		CanonicalName: "Field_Kind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Diagnostic::MessageCatalog::Field_Definition",

		CanonicalName: "Field_Definition",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Diagnostic::MessageCatalog::Telemetry_Projection",

		CanonicalName: "Telemetry_Projection",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Diagnostic::MessageCatalog::Log_Projection",

		CanonicalName: "Log_Projection",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Diagnostic::MessageCatalog::Row",

		CanonicalName: "Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Diagnostic::MessageCatalog::Diagnostic_Row",

		CanonicalName: "Diagnostic_Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Diagnostic::Severity",

		CanonicalName: "Severity",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Diagnostic::Correlation",

		CanonicalName: "Correlation",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Diagnostic::Limits",

		CanonicalName: "Limits",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Diagnostic::Record",

		CanonicalName: "Record",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Diagnostic::DiagnosticContainer",

		CanonicalName: "DiagnosticContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Diagnostic::DiagnosticNotice",

		CanonicalName: "DiagnosticNotice",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Diagnostic::Snapshot",

		CanonicalName: "Snapshot",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Diagnostic::Registry",

		CanonicalName: "Registry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Dictionary::Error::Enum",

		CanonicalName: "DictionaryErrorEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Digest::Fnv64::Value::Struct",

		CanonicalName: "Fnv64ValueRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Digest::Rows::Builder",

		CanonicalName: "Builder",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Digest::Stream::Struct",

		CanonicalName: "DigestStream",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Channel_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Digest::Stream::Writer",

		CanonicalName: "Writer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Digest::Stream::Reader",

		CanonicalName: "Reader",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Environment::Baked::Snapshot",

		CanonicalName: "Snapshot",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Environment::Registry::Kind",

		CanonicalName: "Kind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Environment::Registry::Scope",

		CanonicalName: "Scope",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Scope",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Environment::Registry::Row",

		CanonicalName: "Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Environment::Toolchain::Descriptor::Capability",

		CanonicalName: "Capability",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Environment::Toolchain::Descriptor::Descriptor",

		CanonicalName: "Descriptor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Environment::Toolchain::Diagnostic::Diagnostic",

		CanonicalName: "Diagnostic",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Environment::Toolchain::Requirement::Requirement",

		CanonicalName: "Requirement",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Environment::Toolchain::Resolution::Source",

		CanonicalName: "Source",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Environment::Toolchain::Resolution::Status",

		CanonicalName: "Status",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Environment::Toolchain::Resolution::Resolution",

		CanonicalName: "Resolution",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Environment::Toolchain::Tool::Tool",

		CanonicalName: "Tool",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Environment::Toolchain::Version::Version",

		CanonicalName: "Version",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::ErrorTaxonomy::Category",

		CanonicalName: "Category",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::ErrorTaxonomy::Severity",

		CanonicalName: "Severity",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::ErrorTaxonomy::Shape",

		CanonicalName: "Shape",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::ErrorTaxonomy::Entry",

		CanonicalName: "Entry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::ErrorTaxonomy::ErrorEntryContainer",

		CanonicalName: "ErrorEntryContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::ErrorTaxonomy::ErrorEntryNotice",

		CanonicalName: "ErrorEntryNotice",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::ErrorTaxonomy::Failure",

		CanonicalName: "Failure",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::ErrorTaxonomy::FailureContainer",

		CanonicalName: "FailureContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::ErrorTaxonomy::FailureNotice",

		CanonicalName: "FailureNotice",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Execution::BestEffort::Attempt::Attempt",

		CanonicalName: "Attempt",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Execution::BestEffort::Attempted::Attempted",

		CanonicalName: "Attempted",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Execution::BestEffort::Metrics::Metrics",

		CanonicalName: "Metrics",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Execution::BestEffort::Outcome::Outcome",

		CanonicalName: "Outcome",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Execution::BestEffort::OutcomeKind::OutcomeKind",

		CanonicalName: "OutcomeKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Execution::BestEffort::Retryable::Retryable",

		CanonicalName: "Retryable",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Execution::BestEffort::RetryPolicy::RetryPolicy",

		CanonicalName: "RetryPolicy",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Execution::BestEffort::Skip::Skip",

		CanonicalName: "Skip",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Execution::Handle::Handle",

		CanonicalName: "Handle",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Execution::Handle::State",

		CanonicalName: "State",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Execution::Handle::LaneState",

		CanonicalName: "LaneState",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Execution::Handle::Overloaded",

		CanonicalName: "Overloaded",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Execution::Handle::Unavailable",

		CanonicalName: "Unavailable",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Execution::Handle::WaitingGuard",

		CanonicalName: "WaitingGuard",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Execution::Handle::SettleGuard",

		CanonicalName: "SettleGuard",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Execution::InLane::Reset",

		CanonicalName: "Reset",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Execution::Lane::Enum",

		CanonicalName: "ExecutionLane",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Execution::Metrics::LaneSnapshot",

		CanonicalName: "LaneSnapshot",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Execution::Metrics::Snapshot",

		CanonicalName: "Snapshot",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Execution::Recovery::Action::Action",

		CanonicalName: "Action",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Execution::Recovery::Decision::Decision",

		CanonicalName: "Decision",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Execution::Recovery::Failure_Class::Failure_Class",

		CanonicalName: "Failure_Class",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Execution::Recovery::Idempotency::Idempotency",

		CanonicalName: "Idempotency",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Execution::Recovery::Jitter::Jitter",

		CanonicalName: "Jitter",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Execution::Recovery::OperationClass::OperationClass",

		CanonicalName: "OperationClass",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Execution::Recovery::Policy::Policy",

		CanonicalName: "Policy",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Execution::Recovery::Policy_Row::Policy_Row",

		CanonicalName: "Policy_Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Execution::Recovery::Retryability::Retryability",

		CanonicalName: "Retryability",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Execution::Spawn::Admission",

		CanonicalName: "Admission",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Execution::Spawn::Backpressure",

		CanonicalName: "Backpressure",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Execution::Spawn::Policy",

		CanonicalName: "Policy",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Execution::Spawn::Outcome",

		CanonicalName: "Outcome",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Execution::Spawn::Refused",

		CanonicalName: "Refused",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Execution::Topology::Tokio",

		CanonicalName: "Tokio",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Execution::Topology::Rayon",

		CanonicalName: "Rayon",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Execution::Topology::Topology",

		CanonicalName: "Topology",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Execution::Worker::Workload",

		CanonicalName: "Workload",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Execution::Worker::Resources",

		CanonicalName: "Resources",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::ExtensionCompatibility::Refusal",

		CanonicalName: "Refusal",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::ExtensionCompatibility::Compatibility",

		CanonicalName: "Compatibility",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::ExtensionCompatibility::ManifestFacts",

		CanonicalName: "ManifestFacts",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::ExtensionCompatibility::Request",

		CanonicalName: "Request",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::ExtensionCompatibility::Range_Version",

		CanonicalName: "Range_Version",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::ExtensionCompatibility::Prim",

		CanonicalName: "Prim",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::ExtensionCompatibility::Engine_Range",

		CanonicalName: "Engine_Range",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::ExtensionManifest::MenuRow",

		CanonicalName: "MenuRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::ExtensionManifest::KeybindingRow",

		CanonicalName: "KeybindingRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::ExtensionManifest::ConfigurationRow",

		CanonicalName: "ConfigurationRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::ExtensionManifest::ConfigurationDefaultRow",

		CanonicalName: "ConfigurationDefaultRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::ExtensionManifest::ViewRow",

		CanonicalName: "ViewRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::ExtensionManifest::ViewContainerRow",

		CanonicalName: "ViewContainerRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::ExtensionManifest::LanguageRow",

		CanonicalName: "LanguageRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::ExtensionManifest::GrammarRow",

		CanonicalName: "GrammarRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::ExtensionManifest::ThemeRow",

		CanonicalName: "ThemeRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::ExtensionManifest::SectionRow",

		CanonicalName: "SectionRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::ExtensionManifest::Manifest",

		CanonicalName: "Manifest",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::FactScan::Configuration::Struct",

		CanonicalName: "FactScanConfigurationRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::FactScan::Lock::Exclusive::Guard",

		CanonicalName: "Guard",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::FactScan::Metrics::Counters",

		CanonicalName: "Counters",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::FactScan::Record::Struct",

		CanonicalName: "FactScanRecordRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::FactScan::Stats::Struct",

		CanonicalName: "FactScanStatsRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::FactSnapshot::Table",

		CanonicalName: "Table",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::FactSnapshot::Upstream",

		CanonicalName: "Upstream",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::FactSnapshot::Manifest",

		CanonicalName: "Manifest",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::FactSnapshot::Problem",

		CanonicalName: "Problem",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::FactSnapshot::Freshness",

		CanonicalName: "Freshness",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::FactSnapshot::Sources",

		CanonicalName: "Sources",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::File::CopyChanged::Fault",

		CanonicalName: "Fault",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::File::CopyChanged::Utf8_Stream",

		CanonicalName: "Utf8_Stream",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::File::CopyChanged::Copy_Reader",

		CanonicalName: "Copy_Reader",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::File::Port::Async::Box_Future",

		CanonicalName: "Box_Future",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::File::Port::Async::Trait",

		CanonicalName: "PortAsync",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::File::Port::Async::Adapter",

		CanonicalName: "Adapter",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::File::Port::Async::Transport_Trait",

		CanonicalName: "Transport_Trait",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::File::Port::Async::Remote",

		CanonicalName: "Remote",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::File::Port::Entry::Struct",

		CanonicalName: "PortEntryRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::File::Port::Entry_Kind::Enum",

		CanonicalName: "PortEntry_Kind",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::File::Port::Error::Enum",

		CanonicalName: "PortErrorEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::File::Port::Kind::Enum",

		CanonicalName: "PortKindEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::File::Port::Local::Struct",

		CanonicalName: "PortLocal",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::File::Port::Metadata::Struct",

		CanonicalName: "PortMetadataRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::File::Port::Provider::Trait",

		CanonicalName: "PortProvider",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::File::Port::Remote::Transport_Trait",

		CanonicalName: "Transport_Trait",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::File::Port::Remote::Struct",

		CanonicalName: "PortRemoteRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::File::Port::Remote::Function_Transport",

		CanonicalName: "Function_Transport",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::File::Port::Request::Enum",

		CanonicalName: "PortRequestEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::File::Port::Response::Enum",

		CanonicalName: "PortResponseEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::File::Port::Virtual::State",

		CanonicalName: "State",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::File::Port::Virtual::Struct",

		CanonicalName: "PortVirtual",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::File::Port::Watch::Struct",

		CanonicalName: "PortWatch",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::File::Transaction::Options",

		CanonicalName: "Options",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::File::Transaction::State",

		CanonicalName: "State",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::File::Transaction::Entry_State",

		CanonicalName: "Entry_State",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::File::Transaction::Entry_Report",

		CanonicalName: "Entry_Report",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::File::Transaction::Report",

		CanonicalName: "Report",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::File::Transaction::Failure",

		CanonicalName: "Failure",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::File::Transaction::Recovery_Report",

		CanonicalName: "Recovery_Report",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::File::Transaction::Pending",

		CanonicalName: "Pending",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Placeholder",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::File::Transaction::Journal_Entry",

		CanonicalName: "Journal_Entry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::File::Transaction::Journal",

		CanonicalName: "Journal",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::File::Transaction::Classified_Target",

		CanonicalName: "Classified_Target",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::File::Transaction::Transaction",

		CanonicalName: "Transaction",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Glob::Cache::Key",

		CanonicalName: "Key",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Glob::Compile::Pattern",

		CanonicalName: "Pattern",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Glob::Compile::Token",

		CanonicalName: "Token",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::HTML::Attribute::Struct",

		CanonicalName: "HTMLAttribute",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Field_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Identity::IdentifierError",

		CanonicalName: "IdentifierError",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Identity::Counter",

		CanonicalName: "Counter",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Map::Error::Enum",

		CanonicalName: "MapErrorEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Markdown::Table::Align::Enum",

		CanonicalName: "TableAlign",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Markdown::Table::Format::Markup::Node::Struct",

		CanonicalName: "MarkupNode",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Markdown::Table::Table::Struct",

		CanonicalName: "TableTableRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Collection_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Object::Dom::Audit",

		CanonicalName: "Audit",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Object::Entry::Entry",

		CanonicalName: "Entry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Object::Entry::Receipt",

		CanonicalName: "Receipt",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Object::Entry::Counters",

		CanonicalName: "Counters",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Object::Key::Key",

		CanonicalName: "Key",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Object::Owner::Owner",

		CanonicalName: "Owner",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Object::Registry::State",

		CanonicalName: "State",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Object::Registry::Registry",

		CanonicalName: "Registry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Object::Rejection::Rejection",

		CanonicalName: "Rejection",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Persistence::Change::Kind",

		CanonicalName: "Kind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Persistence::Change::Event",

		CanonicalName: "Event",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Persistence::Error::Error",

		CanonicalName: "Error",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Persistence::Options::Options",

		CanonicalName: "Options",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Persistence::Record::Record",

		CanonicalName: "Record",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Persistence::Record::Decoded",

		CanonicalName: "Decoded",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Persistence::Schema::Legacy",

		CanonicalName: "Legacy",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Persistence::Schema::Field_Kind",

		CanonicalName: "Field_Kind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Persistence::Schema::Field",

		CanonicalName: "Field",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Field",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Persistence::Schema::Schema",

		CanonicalName: "Schema",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Persistence::Store::Loaded",

		CanonicalName: "Loaded",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Persistence::Store::Modified",

		CanonicalName: "Modified",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Persistence::Store::Store",

		CanonicalName: "Store",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Persistence::Store::Inner",

		CanonicalName: "Inner",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Persistence::Store::Pending",

		CanonicalName: "Pending",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Placeholder",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Persistence::Store::Source",

		CanonicalName: "Source",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Platform::Memory::Memory_Status",

		CanonicalName: "Memory_Status",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Platform::Process::Supervisor::Child_Specification::ChildSpecification",

		CanonicalName: "ChildSpecification",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Platform::Process::Supervisor::Log_Record::Log_Stream",

		CanonicalName: "Log_Stream",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Platform::Process::Supervisor::Log_Record::Log_Record",

		CanonicalName: "Log_Record",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Platform::Process::Supervisor::Readiness_Probe::Readiness_Probe",

		CanonicalName: "Readiness_Probe",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Platform::Process::Supervisor::Readiness_Probe::Readiness_Failure",

		CanonicalName: "Readiness_Failure",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Platform::Process::Supervisor::Restart_Policy::Restart_Policy",

		CanonicalName: "Restart_Policy",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Platform::Process::Supervisor::Restart_Policy::Restart_Refusal",

		CanonicalName: "Restart_Refusal",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Platform::Process::Supervisor::Restart_Policy::Restart_Decision",

		CanonicalName: "Restart_Decision",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Platform::Process::Supervisor::Restart_Policy::Restart_Begin",

		CanonicalName: "Restart_Begin",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Platform::Process::Supervisor::Runtime::Start_Error",

		CanonicalName: "Start_Error",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Platform::Process::Supervisor::Runtime::Handle",

		CanonicalName: "Handle",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Platform::Process::Supervisor::Runtime::Attempt_Control",

		CanonicalName: "Attempt_Control",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Platform::Process::Supervisor::Runtime::Supervisor_Inner",

		CanonicalName: "Supervisor_Inner",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Platform::Process::Supervisor::Supervisor_Event::Event_Sink",

		CanonicalName: "Event_Sink",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Platform::Process::Supervisor::Supervisor_Event::Supervisor_Event",

		CanonicalName: "Supervisor_Event",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Platform::Process::Supervisor::Supervisor_State::Phase",

		CanonicalName: "Phase",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Platform::Process::Supervisor::Supervisor_State::Readiness_State",

		CanonicalName: "Readiness_State",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Platform::Process::Supervisor::Supervisor_State::Exit_Facts",

		CanonicalName: "Exit_Facts",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Platform::Process::Supervisor::Supervisor_State::Supervisor_Snapshot",

		CanonicalName: "Supervisor_Snapshot",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Platform::Process::Supervisor::Supervisor_State::Stop_Effect",

		CanonicalName: "Stop_Effect",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Platform::Process::Supervisor::Supervisor_State::Supervisor_State",

		CanonicalName: "Supervisor_State",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Platform::Process::Usage::Usage",

		CanonicalName: "Usage",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Platform::Process::Usage::Job_Basic_Accounting_Information",

		CanonicalName: "Job_Basic_Accounting_Information",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Information",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Platform::Process::Usage::Process_Memory_Counter",

		CanonicalName: "Process_Memory_Counter",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Platform::Process::Policy",

		CanonicalName: "Policy",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Platform::Process::Expected",

		CanonicalName: "Expected",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Platform::Process::Observed",

		CanonicalName: "Observed",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Platform::Process::Verdict",

		CanonicalName: "Verdict",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Platform::Process::Sweep_Candidate",

		CanonicalName: "Sweep_Candidate",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Platform::Process::Sweep_Report",

		CanonicalName: "Sweep_Report",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Platform::Process::Lease",

		CanonicalName: "Lease",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Platform::Process::Job_Basic_Limit_Information",

		CanonicalName: "Job_Basic_Limit_Information",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Information",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Platform::Process::Job_IO_Counters",

		CanonicalName: "Job_IO_Counters",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Platform::Process::Job_Extended_Limit_Information",

		CanonicalName: "Job_Extended_Limit_Information",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Information",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Platform::Process::File_Time",

		CanonicalName: "File_Time",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Platform::Process::Unicode_String",

		CanonicalName: "Unicode_String",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Platform::Process::Process_Entry",

		CanonicalName: "Process_Entry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Platform::Retry_Lock::Policy",

		CanonicalName: "Policy",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Predicate::Evaluation::Enum",

		CanonicalName: "PredicateEvaluationEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Predicate::Enum",

		CanonicalName: "HostedPredicateEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Process::Capture::Capture",

		CanonicalName: "Capture",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Process::Child::Child",

		CanonicalName: "Child",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Process::Error::Error",

		CanonicalName: "Error",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Process::Outcome::Outcome",

		CanonicalName: "Outcome",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Process::Output::Output",

		CanonicalName: "Output",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Process::Run::Stop",

		CanonicalName: "Stop",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Process::Run::Abort_On_Drop",

		CanonicalName: "Abort_On_Drop",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Process::Specification::Specification",

		CanonicalName: "Specification",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Process::Status::Status",

		CanonicalName: "Status",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Process::Stdin::Stdin",

		CanonicalName: "Stdin",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Process::Terminate::Guard",

		CanonicalName: "Guard",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Provenance::Emit::Comment",

		CanonicalName: "Comment",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Provenance::Emit::Generator",

		CanonicalName: "Generator",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Provenance::Parse::Banner",

		CanonicalName: "Banner",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Regex::Compile::Options::Struct",

		CanonicalName: "CompileOptionsRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Registration::Broker::Broker",

		CanonicalName: "Broker",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Registration::Entry::Entry",

		CanonicalName: "Entry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Registration::Key::Key",

		CanonicalName: "Key",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Registration::Key_Kind::Key_Kind",

		CanonicalName: "Key_Kind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Registration::Outcome::Outcome",

		CanonicalName: "Outcome",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Registration::Refusal::Refusal",

		CanonicalName: "Refusal",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Registration::Refusal_Kind::Refusal_Kind",

		CanonicalName: "Refusal_Kind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Remap::AffinePacking::AffinePacking",

		CanonicalName: "AffinePacking",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Remap::AssociativeCombine::AssociativeCombine",

		CanonicalName: "AssociativeCombine",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Remap::BitSwizzle::BitSwizzle",

		CanonicalName: "BitSwizzle",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Remap::Collision::Collision",

		CanonicalName: "Collision",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Remap::CollisionPolicy::CollisionPolicy",

		CanonicalName: "CollisionPolicy",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Remap::Combine::Combine",

		CanonicalName: "Combine",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Remap::CommutativeCombine::CommutativeCombine",

		CanonicalName: "CommutativeCombine",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Remap::ComponentProduct::ComponentProduct",

		CanonicalName: "ComponentProduct",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Remap::ComponentProduct::SourceKey",

		CanonicalName: "SourceKey",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Remap::ComponentProduct::DestinationKey",

		CanonicalName: "DestinationKey",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Remap::Compose::Compose",

		CanonicalName: "Compose",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Remap::Compose::SourceKey",

		CanonicalName: "SourceKey",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Remap::Compose::DestinationKey",

		CanonicalName: "DestinationKey",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Remap::ContiguousModulo::ContiguousModulo",

		CanonicalName: "ContiguousModulo",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Remap::DenseView::DenseView",

		CanonicalName: "DenseView",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Remap::Entry::Entry",

		CanonicalName: "Entry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Remap::EntryDescriptor::EntryDescriptor",

		CanonicalName: "EntryDescriptor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Remap::FoldOrder::FoldOrder",

		CanonicalName: "FoldOrder",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Remap::FullRankAffine::FullRankAffine",

		CanonicalName: "FullRankAffine",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Remap::Grouped::Grouped",

		CanonicalName: "Grouped",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Remap::KeepKey::KeepKey",

		CanonicalName: "KeepKey",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Remap::Key::Key",

		CanonicalName: "Key",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Remap::Layout::Layout",

		CanonicalName: "Layout",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Remap::LiftKeyMap::LiftKeyMap",

		CanonicalName: "LiftKeyMap",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Remap::LiftKeyMap::SourceKey",

		CanonicalName: "SourceKey",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Remap::LiftKeyMap::SourceValue",

		CanonicalName: "SourceValue",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Remap::LiftKeyMap::DestinationKey",

		CanonicalName: "DestinationKey",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Remap::LiftKeyMap::OutputValue",

		CanonicalName: "OutputValue",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Remap::MapKey::MapKey",

		CanonicalName: "MapKey",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Remap::MapKey::SourceKey",

		CanonicalName: "SourceKey",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Remap::MapKey::DestinationKey",

		CanonicalName: "DestinationKey",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Remap::MonotoneAffine::MonotoneAffine",

		CanonicalName: "MonotoneAffine",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Remap::Parallel::DenseKey::DenseKey",

		CanonicalName: "DenseKey",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Remap::Parallel::ScatterSparse::NeverCombine",

		CanonicalName: "NeverCombine",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Remap::Parallel::Pool",

		CanonicalName: "Pool",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Remap::Parallel::Pool#2",

		CanonicalName: "Pool",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Remap::Permute::Permute",

		CanonicalName: "Permute",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Remap::Project::Project",

		CanonicalName: "Project",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Remap::Project::SourceKey",

		CanonicalName: "SourceKey",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Remap::Project::DestinationKey",

		CanonicalName: "DestinationKey",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Remap::ProjectError::ProjectError",

		CanonicalName: "ProjectError",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Remap::Refusal::Refusal",

		CanonicalName: "Refusal",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Remap::RefusalReason::RefusalReason",

		CanonicalName: "RefusalReason",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Remap::RemapDescriptor::RemapDescriptor",

		CanonicalName: "RemapDescriptor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Remap::RemapError::RemapError",

		CanonicalName: "RemapError",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Remap::RepairHint::RepairHint",

		CanonicalName: "RepairHint",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Remap::Scanned::Scanned",

		CanonicalName: "Scanned",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Remap::StructuralInjectivity::StructuralInjectivity",

		CanonicalName: "StructuralInjectivity",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Remap::StructuralProof::StructuralProof",

		CanonicalName: "StructuralProof",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Remap::Truncate::Truncate",

		CanonicalName: "Truncate",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Remap::Truncate::SourceKey",

		CanonicalName: "SourceKey",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Remap::Truncate::DestinationKey",

		CanonicalName: "DestinationKey",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Remap::Verified::Verified",

		CanonicalName: "Verified",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Remap::Widen::Widen",

		CanonicalName: "Widen",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Remap::Widen::SourceKey",

		CanonicalName: "SourceKey",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Remap::Widen::DestinationKey",

		CanonicalName: "DestinationKey",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Remap::WidenBy::WidenBy",

		CanonicalName: "WidenBy",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Remap::WidenBy::SourceKey",

		CanonicalName: "SourceKey",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Remap::WidenBy::SourceValue",

		CanonicalName: "SourceValue",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Remap::WidenBy::DestinationKey",

		CanonicalName: "DestinationKey",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Remap::WidenBy::OutputValue",

		CanonicalName: "OutputValue",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Scan::Cache::File_Record",

		CanonicalName: "File_Record",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Scan::Cache::Directory_Record",

		CanonicalName: "Directory_Record",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Scan::Cache::Parsed_Record",

		CanonicalName: "Parsed_Record",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Scan::Cache::State",

		CanonicalName: "State",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Scan::Cache::Collect_Report",

		CanonicalName: "Collect_Report",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Scan::Cache::Verdict",

		CanonicalName: "Verdict",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Scan::Metrics::Counters",

		CanonicalName: "Counters",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Scan::Metrics::Snapshot",

		CanonicalName: "Snapshot",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Scan::Options::Struct",

		CanonicalName: "ScanOptionsRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Scan::Tree::Directory_Payload",

		CanonicalName: "Directory_Payload",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::SessionScope::Stale_Generation",

		CanonicalName: "Stale_Generation",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::SessionScope::State",

		CanonicalName: "State",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::SessionScope::SessionScope",

		CanonicalName: "SessionScope",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Scope",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Stage::Budget::Policy",

		CanonicalName: "Policy",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Stage::Budget::Verdict",

		CanonicalName: "Verdict",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Stage::Budget::Evaluation",

		CanonicalName: "Evaluation",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Stage::Budget::Sample",

		CanonicalName: "Sample",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Stage::Budget::Evaluation_Row",

		CanonicalName: "Evaluation_Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Stage::Budget::Report",

		CanonicalName: "Report",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Stage::Cache::Output",

		CanonicalName: "Output",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Stage::Cache::Marker",

		CanonicalName: "Marker",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Stage::Cache::Identity",

		CanonicalName: "Identity",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Stage::Cache::Output_State",

		CanonicalName: "Output_State",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Stage::Cache::Probe",

		CanonicalName: "Probe",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Stage::Cache::Output_Class",

		CanonicalName: "Output_Class",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Stage::Cache::Verified_Output",

		CanonicalName: "Verified_Output",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Stage::Cache_Status",

		CanonicalName: "Cache_Status",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Stage::Why_Rebuilt",

		CanonicalName: "Why_Rebuilt",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Stage::Detail",

		CanonicalName: "Detail",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Stage::Measured",

		CanonicalName: "Measured",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Stage::Record",

		CanonicalName: "Record",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Stage::StageRecordContainer",

		CanonicalName: "StageRecordContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Stage::StageRecordNotice",

		CanonicalName: "StageRecordNotice",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Stage::Sink",

		CanonicalName: "Sink",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Template::Mode::Enum",

		CanonicalName: "TemplateModeEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Text::Builder::Struct",

		CanonicalName: "TextBuilderRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Time::Clock::Clock",

		CanonicalName: "Clock",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Time::Manual_Clock::Manual_Clock",

		CanonicalName: "Manual_Clock",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Time::Manual_Clock::State",

		CanonicalName: "State",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Time::Scope::Reason",

		CanonicalName: "Reason",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Scope",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Time::Scope::Cleanup_Slot",

		CanonicalName: "Cleanup_Slot",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Time::Scope::State",

		CanonicalName: "State",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Time::Scope::Inner",

		CanonicalName: "Inner",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Scope",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Time::Scope::Scope",

		CanonicalName: "Scope",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Scope",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Time::Scope::Snapshot",

		CanonicalName: "Snapshot",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Time::Scope::Cleanup_Guard",

		CanonicalName: "Cleanup_Guard",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Time::Sleep::Outcome",

		CanonicalName: "Outcome",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Time::System_Clock::System_Clock",

		CanonicalName: "System_Clock",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Watch::Adapter::Adapter",

		CanonicalName: "Adapter",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Watch::Event::Event",

		CanonicalName: "Event",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Watch::Kind::Kind",

		CanonicalName: "Kind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Watch::Session::Session",

		CanonicalName: "Session",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Watch::Submit_Outcome::Submit_Outcome",

		CanonicalName: "Submit_Outcome",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Watch::Tick_Outcome::Tick_Outcome",

		CanonicalName: "Tick_Outcome",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Workspace::Declaration",

		CanonicalName: "Declaration",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Declaration",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Test::Cache::Sample",

		CanonicalName: "Sample",

		NewPath: None,

		Classification: "Test_Reviewed_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Test::Cache::Held",

		CanonicalName: "Held",

		NewPath: None,

		Classification: "Test_Reviewed_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Test::Cache::Script_Row",

		CanonicalName: "Script_Row",

		NewPath: None,

		Classification: "Test_Reviewed_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Test::Derivation::Value",

		CanonicalName: "Value",

		NewPath: None,

		Classification: "Test_Reviewed_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Test::Derivation::TextInput",

		CanonicalName: "TextInput",

		NewPath: None,

		Classification: "Test_Reviewed_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Test::Derivation::TextDomain",

		CanonicalName: "TextDomain",

		NewPath: None,

		Classification: "Test_Reviewed_Domain",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Test::Derivation::UpperInput",

		CanonicalName: "UpperInput",

		NewPath: None,

		Classification: "Test_Reviewed_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Test::Derivation::UpperDomain",

		CanonicalName: "UpperDomain",

		NewPath: None,

		Classification: "Test_Reviewed_Domain",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Test::Derivation::LoopDomain",

		CanonicalName: "LoopDomain",

		NewPath: None,

		Classification: "Test_Reviewed_Domain",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Test::Derivation::Recorder",

		CanonicalName: "Recorder",

		NewPath: None,

		Classification: "Test_Reviewed_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Test::Derivation::Refusing",

		CanonicalName: "Refusing",

		NewPath: None,

		Classification: "Test_Reviewed_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Test::Derivation::CachedInput",

		CanonicalName: "CachedInput",

		NewPath: None,

		Classification: "Test_Reviewed_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Test::Derivation::CachedDomain",

		CanonicalName: "CachedDomain",

		NewPath: None,

		Classification: "Test_Reviewed_Domain",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Test::Derivation::ZeroIdentityDomain",

		CanonicalName: "ZeroIdentityDomain",

		NewPath: None,

		Classification: "Test_Reviewed_Domain",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Test::Derivation::OverrideIdentityDomain",

		CanonicalName: "OverrideIdentityDomain",

		NewPath: None,

		Classification: "Test_Reviewed_Domain",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Test::Derivation::OpaqueDomain",

		CanonicalName: "OpaqueDomain",

		NewPath: None,

		Classification: "Test_Reviewed_Domain",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Test::Derivation::ConditionalInput",

		CanonicalName: "ConditionalInput",

		NewPath: None,

		Classification: "Test_Reviewed_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Test::Derivation::ConditionalDomain",

		CanonicalName: "ConditionalDomain",

		NewPath: None,

		Classification: "Test_Reviewed_Domain",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Test::ExecutionSizing::Mark",

		CanonicalName: "Mark",

		NewPath: None,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Test::FactScan::Payload",

		CanonicalName: "Payload",

		NewPath: None,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Test::Remap::AddCount",

		CanonicalName: "AddCount",

		NewPath: None,

		Classification: "Test_Reviewed_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Test::Remap::AddFloat",

		CanonicalName: "AddFloat",

		NewPath: None,

		Classification: "Test_Reviewed_Transformation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Test::Remap::JoinText",

		CanonicalName: "JoinText",

		NewPath: None,

		Classification: "Test_Reviewed_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Test::Remap::CountedCombine",

		CanonicalName: "CountedCombine",

		NewPath: None,

		Classification: "Test_Reviewed_Transformation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Test::StageCache::Environment_Restore",

		CanonicalName: "Environment_Restore",

		NewPath: None,

		Classification: "Test_Reviewed_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Identity::BuildInfo::Input::Struct",

		CanonicalName: "BuildInfoInputRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Identity::BuildInfo::Model::Struct",

		CanonicalName: "BuildInfoModelRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Identity::Canonical::sealed::Sealed",

		CanonicalName: "Sealed",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Identity::Canonical::Value",

		CanonicalName: "Value",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Identity::Configuration::Struct",

		CanonicalName: "IdentityConfigurationRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Identity::Coverage::Wire::Struct",

		CanonicalName: "CoverageWire",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Channel_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Identity::Coverage::Enum",

		CanonicalName: "IdentityCoverageEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Identity::Digest::Type",

		CanonicalName: "IdentityDigest",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Property_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Identity::Domain::Name::Type::Type",

		CanonicalName: "DomainNameType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Semantic_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Identity::Domain::Question::Enum",

		CanonicalName: "DomainQuestion",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Identity::Error::Enum",

		CanonicalName: "IdentityErrorEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Identity::Error::Result::Type",

		CanonicalName: "ErrorResultType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Identity::Evidence::Struct",

		CanonicalName: "IdentityEvidence",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Identity::Inventory::Class::Enum",

		CanonicalName: "InventoryClass",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Identity::Inventory::Environment::Struct",

		CanonicalName: "InventoryEnvironment",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Environment_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Identity::Inventory::Tests::Fixture",

		CanonicalName: "Fixture",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Identity::Inventory::Struct",

		CanonicalName: "IdentityInventory",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Identity::Struct",

		CanonicalName: "IdentityIdentity",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Identity::Profile::Enum",

		CanonicalName: "IdentityProfile",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Identity::Render::Address::Struct",

		CanonicalName: "RenderAddress",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Identity::Render::Projection::Enum",

		CanonicalName: "RenderProjection",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Identity::Schema::Type",

		CanonicalName: "IdentitySchema",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Schema_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Identity::Snapshot::Entry::Struct",

		CanonicalName: "SnapshotEntryRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Identity::Snapshot::Tree::Struct",

		CanonicalName: "SnapshotTree",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Identity::Snapshot::Struct",

		CanonicalName: "IdentitySnapshotRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Kernel::Algebra::Algebra",

		CanonicalName: "Algebra",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Kernel::Carried::Struct",

		CanonicalName: "KernelCarried",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Kernel::Coalgebra::Coalgebra",

		CanonicalName: "Coalgebra",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Kernel::Fix::Error::Enum",

		CanonicalName: "FixErrorEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Kernel::For::Struct",

		CanonicalName: "KernelFor",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Kernel::Group::Struct",

		CanonicalName: "KernelGroup",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Group_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Kernel::Identity::Digest::Type",

		CanonicalName: "IdentityDigest",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Kernel::Lens::Struct",

		CanonicalName: "KernelLens",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Kernel::Optional::Enum",

		CanonicalName: "KernelOptional",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Kernel::Position::Struct",

		CanonicalName: "KernelPosition",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Kernel::Recursor::Recursor",

		CanonicalName: "Recursor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Kernel::Refusal::Kind::Enum",

		CanonicalName: "RefusalKindEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Kernel::Refusal::Struct",

		CanonicalName: "KernelRefusal",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Kernel::Shape::Enum",

		CanonicalName: "KernelShapeEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Kernel::Test::Support::Algebra::Arity::Struct",

		CanonicalName: "AlgebraArity",

		NewPath: None,

		Classification: "Test_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Kernel::Test::Support::Algebra::Count::Struct",

		CanonicalName: "AlgebraCount",

		NewPath: None,

		Classification: "Test_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Kernel::Test::Support::Lens::Person::Struct",

		CanonicalName: "LensPerson",

		NewPath: None,

		Classification: "Test_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Kernel::Test::Support::Recursor::Double::Struct",

		CanonicalName: "RecursorDouble",

		NewPath: None,

		Classification: "Test_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Kernel::Test::Support::Recursor::Refuse::Struct",

		CanonicalName: "RecursorRefuse",

		NewPath: None,

		Classification: "Test_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Lexical::Carrier::BlockBody::Struct",

		CanonicalName: "CarrierBlockBody",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Lexical::Carrier::BlockRow",

		CanonicalName: "BlockRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Lexical::Carrier::DeclarationBody::Struct",

		CanonicalName: "CarrierDeclarationBody",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Lexical::Carrier::DeclarationRow",

		CanonicalName: "DeclarationRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Lexical::Carrier::TableBody::Struct",

		CanonicalName: "CarrierTableBody",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Lexical::Carrier::TableRow",

		CanonicalName: "TableRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Lexical::Declare::Block::Body::Enum",

		CanonicalName: "BlockBodyEnumType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Lexical::Declare::Block::Declaration::Struct",

		CanonicalName: "BlockDeclaration",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Declaration_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Lexical::Declare::Block::Step::Struct",

		CanonicalName: "BlockStepRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Lexical::Declare::Block::Struct",

		CanonicalName: "DeclareBlock",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Lexical::Declare::Cursor::Struct",

		CanonicalName: "DeclareCursor",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Lexical::Declare::Folder::Struct",

		CanonicalName: "DeclareFolder",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Lexical::Declare::Index::Struct",

		CanonicalName: "DeclareIndex",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Collection_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Lexical::Lexeme::Piece::Token::Delimiter::Enum",

		CanonicalName: "TokenDelimiter",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Lexical::Lexeme::Piece::Token::Kind::Enum",

		CanonicalName: "TokenKindEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Lexical::Lexeme::Piece::Token::Leaf::Struct",

		CanonicalName: "TokenLeaf",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Lexical::Lexeme::Piece::Tree::Group::Struct",

		CanonicalName: "TreeGroup",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Group_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Lexical::Lexeme::Piece::Enum",

		CanonicalName: "LexemePiece",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Lexical::Pipeline::Expand::Step::Struct",

		CanonicalName: "ExpandStepRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Lexical::Pipeline::Table::Atom::Struct",

		CanonicalName: "TableAtom",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Lexical::Pipeline::Table::Shape::Struct",

		CanonicalName: "TableShapeRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Lexical::Pipeline::Table::Struct",

		CanonicalName: "PipelineTable",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Collection_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Operational::Activation::Activation::Struct",

		CanonicalName: "ActivationActivation",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Operational::Activation::Cue::Struct",

		CanonicalName: "ActivationCue",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Operational::Activation::Guard::Struct",

		CanonicalName: "ActivationGuard",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Constraint_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Operational::Activation::Invocation::Struct",

		CanonicalName: "ActivationInvocation",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Operational::Activation::Machine::Enum",

		CanonicalName: "ActivationMachine",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Operational::Activation::Outcome::Enum",

		CanonicalName: "ActivationOutcomeEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Operational::Activation::Reason::Enum",

		CanonicalName: "ActivationReason",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Operational::Activation::Receipt::Struct",

		CanonicalName: "ActivationReceipt",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Operational::Activation::State::Enum",

		CanonicalName: "ActivationStateEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Operational::Carrier::ContextBody::Struct",

		CanonicalName: "OperationalContextRow",

		NewPath: None,

		Classification: "Removed_CarrierBody",

		Dependencies: &["OperationalContextRow", "ContextKind"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Operational::Carrier::ContextRow",

		CanonicalName: "OperationalContextRow",

		NewPath: None,

		Classification: "Mapped_CanonicalAlias_Container",

		Dependencies: &["OperationalContextRow"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Operational::Carrier::ActivationBody::Struct",

		CanonicalName: "CarrierActivationBody",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Operational::Carrier::ActivationRow",

		CanonicalName: "ActivationRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Operational::Carrier::InvocationBody::Struct",

		CanonicalName: "CarrierInvocationBody",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Operational::Carrier::InvocationRow",

		CanonicalName: "InvocationRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Operational::Carrier::ReceiptBody::Struct",

		CanonicalName: "CarrierReceiptBody",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Operational::Carrier::ReceiptRow",

		CanonicalName: "ReceiptRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Operational::Carrier::CueBody::Struct",

		CanonicalName: "CarrierCueBody",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Operational::Carrier::CueRow",

		CanonicalName: "CueRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Operational::Carrier::GuardBody::Struct",

		CanonicalName: "CarrierGuardBody",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Operational::Carrier::GuardRow",

		CanonicalName: "GuardRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Operational::Context::Restore::Struct",

		CanonicalName: "ContextRestore",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Operational::Context::Type::Struct",

		CanonicalName: "OperationalContextRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Context_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Projective::Carrier::ProjectionBody::Struct",

		CanonicalName: "CarrierProjectionBody",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Projective::Carrier::ProjectionRow",

		CanonicalName: "ProjectionRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Projective::Carrier::ProjectionPlanBody::Struct",

		CanonicalName: "RenderPlanRow",

		NewPath: None,

		Classification: "Removed_CarrierBody",

		Dependencies: &["RenderPlanRow", "ProjectionPlanKind"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Projective::Carrier::ProjectionPlanRow",

		CanonicalName: "RenderPlanRow",

		NewPath: None,

		Classification: "Mapped_CanonicalAlias_Container",

		Dependencies: &["RenderPlanRow"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Projective::Carrier::ProjectionColumnBody::Struct",

		CanonicalName: "RenderColumn",

		NewPath: None,

		Classification: "Removed_CarrierBody",

		Dependencies: &["RenderColumn", "ProjectionColumnKind"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Projective::Carrier::ProjectionColumnRow",

		CanonicalName: "RenderColumn",

		NewPath: None,

		Classification: "Mapped_CanonicalAlias_Container",

		Dependencies: &["RenderColumn"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Projective::Carrier::RenderCellBody::Struct",

		CanonicalName: "RenderCell",

		NewPath: None,

		Classification: "Removed_CarrierBody",

		Dependencies: &["RenderCell", "RenderCellKind"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Projective::Carrier::RenderCellRow",

		CanonicalName: "RenderCell",

		NewPath: None,

		Classification: "Mapped_CanonicalAlias_Container",

		Dependencies: &["RenderCell"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Projective::Render::Cell::Enum",

		CanonicalName: "RenderCell",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Projective::Render::Column::Struct",

		CanonicalName: "RenderColumn",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Field_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Projective::Render::Plan::Struct",

		CanonicalName: "RenderPlanRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Projective::Test::File::Scratch::Struct",

		CanonicalName: "FileScratch",

		NewPath: None,

		Classification: "Test_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Pulse::Capture::Null::Struct",

		CanonicalName: "CaptureNull",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Pulse::Capture::Ring::Struct",

		CanonicalName: "CaptureRing",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Pulse::Capture::Trait::Trait",

		CanonicalName: "PulseCapture",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Pulse::Carrier::SpanBody::Struct",

		CanonicalName: "PulseSpan",

		NewPath: None,

		Classification: "Removed_CarrierBody",

		Dependencies: &["PulseSpan", "SpanKind"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Pulse::Carrier::SpanRow",

		CanonicalName: "PulseSpan",

		NewPath: None,

		Classification: "Mapped_CanonicalAlias_Container",

		Dependencies: &["PulseSpan"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Pulse::Carrier::EntryBody::Struct",

		CanonicalName: "Row",

		NewPath: None,

		Classification: "Removed_CarrierBody",

		Dependencies: &["Row", "RecordKind"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Pulse::Carrier::EntryRow",

		CanonicalName: "Row",

		NewPath: None,

		Classification: "Mapped_CanonicalAlias_Container",

		Dependencies: &["Row", "RecordKind"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Pulse::Carrier::WatchBody::Struct",

		CanonicalName: "RecordWatch",

		NewPath: None,

		Classification: "Removed_CarrierBody",

		Dependencies: &["RecordWatch", "WatchKind"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Pulse::Carrier::WatchRow",

		CanonicalName: "RecordWatch",

		NewPath: None,

		Classification: "Mapped_CanonicalAlias_Container",

		Dependencies: &["RecordWatch"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Pulse::Carrier::CaptureRingBody::Struct",

		CanonicalName: "CaptureRing",

		NewPath: None,

		Classification: "Removed_CarrierBody",

		Dependencies: &["CaptureRing", "CaptureRingKind"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Pulse::Carrier::CaptureRingRow",

		CanonicalName: "CaptureRing",

		NewPath: None,

		Classification: "Mapped_CanonicalAlias_Container",

		Dependencies: &["CaptureRing"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Pulse::Record::Entry::Struct",

		CanonicalName: "Row",

		NewPath: None,

		Classification: "Mapped_CanonicalAlias_Container",

		Dependencies: &["Row", "RecordKind"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Pulse::Record::Watch::Struct",

		CanonicalName: "RecordWatch",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Pulse::Span::Struct",

		CanonicalName: "PulseSpan",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactive::Carrier::ScheduleBody::Struct",

		CanonicalName: "CarrierScheduleBody",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactive::Carrier::ScheduleRow",

		CanonicalName: "ScheduleRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Actor::Outbox::Outbox",

		CanonicalName: "Outbox",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Actor::Proactor::Proactor",

		CanonicalName: "Proactor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Actor::ProactorHandle::ProactorHandle",

		CanonicalName: "ProactorHandle",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Actor::Reactor::Reactor",

		CanonicalName: "Reactor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Actor::ReactorHandle::ReactorHandle",

		CanonicalName: "ReactorHandle",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::BytePort::BytePort",

		CanonicalName: "BytePort",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::BytePort::BytePortReceiver",

		CanonicalName: "BytePortReceiver",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::BytePort::ByteSendError",

		CanonicalName: "ByteSendError",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::BytePort::ByteTrySendError",

		CanonicalName: "ByteTrySendError",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::ByteRing::ByteRing",

		CanonicalName: "ByteRing",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Capability::Capability::Capability",

		CanonicalName: "Capability",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Capability::CapabilitySet::CapabilitySet",

		CanonicalName: "CapabilitySet",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Capability::Coverage::Coverage",

		CanonicalName: "Coverage",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Capability::Fallback::Fallback",

		CanonicalName: "Fallback",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Capability::Plan::Plan",

		CanonicalName: "Plan",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Capability::Requirement::Requirement",

		CanonicalName: "Requirement",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Capability::Resolution::Resolution",

		CanonicalName: "Resolution",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Capability::Route::Route",

		CanonicalName: "Route",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Codec::CodecError::CodecError",

		CanonicalName: "CodecError",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Codec::Shape::Shape",

		CanonicalName: "Shape",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Conformance::Certificate::Certificate",

		CanonicalName: "Certificate",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Conformance::CertificateKind::CertificateContainer",

		CanonicalName: "CertificateContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Conformance::CertificateKind::CertificateNotice",

		CanonicalName: "CertificateNotice",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Conformance::Check::Check",

		CanonicalName: "Check",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Conformance::OracleKind::OracleKind",

		CanonicalName: "OracleKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Conformance::Report::Aggregate",

		CanonicalName: "Aggregate",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Aggregate",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Conformance::Report::Report",

		CanonicalName: "Report",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Conformance::Suite::Suite",

		CanonicalName: "Suite",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Conformance::Verdict::Verdict",

		CanonicalName: "Verdict",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Coverage::Classification::Classification",

		CanonicalName: "Classification",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Coverage::Confidence::Confidence",

		CanonicalName: "Confidence",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Coverage::CoveragePlan::CoveragePlan",

		CanonicalName: "CoveragePlan",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Coverage::CoverageReport::CoverageReport",

		CanonicalName: "CoverageReport",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Coverage::Decision::Decision",

		CanonicalName: "Decision",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Coverage::Flags::Flags",

		CanonicalName: "Flags",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Coverage::GapEntry::GapEntry",

		CanonicalName: "GapEntry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Coverage::GapRing::GapCounts",

		CanonicalName: "GapCounts",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Coverage::GapRing::GapState",

		CanonicalName: "GapState",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Coverage::GapRing::GapRing",

		CanonicalName: "GapRing",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Coverage::Policy::Policy",

		CanonicalName: "Policy",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Coverage::RouteCounts::RouteCounts",

		CanonicalName: "RouteCounts",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Coverage::Rule::Rule",

		CanonicalName: "Rule",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Coverage::RuleKind::RuleKind",

		CanonicalName: "RuleKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Job::CancelToken::CancelToken",

		CanonicalName: "CancelToken",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Job::CancelToken::CancelGuard",

		CanonicalName: "CancelGuard",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Job::Command::JobFuture",

		CanonicalName: "JobFuture",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Job::Command::JobFactory",

		CanonicalName: "JobFactory",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Job::Command::ActorSlot",

		CanonicalName: "ActorSlot",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Slot",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Job::Command::Command",

		CanonicalName: "Command",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Job::Counters::Counters",

		CanonicalName: "Counters",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Job::Event::RejectReason",

		CanonicalName: "RejectReason",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Job::Event::Event",

		CanonicalName: "Event",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Job::Flight::Flight",

		CanonicalName: "Flight",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Job::Forward::Forward",

		CanonicalName: "Forward",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Job::Forward::Completion",

		CanonicalName: "Completion",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Job::Forward::Event",

		CanonicalName: "Event",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Job::Handle::Handle",

		CanonicalName: "Handle",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Job::Handle::HandleInner",

		CanonicalName: "HandleInner",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Job::JobError::JobError",

		CanonicalName: "JobError",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Job::Options::Options",

		CanonicalName: "Options",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Job::Record::Record",

		CanonicalName: "Record",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Job::RecordCause::RecordCause",

		CanonicalName: "RecordCause",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Job::RecordKind::RecordKind",

		CanonicalName: "RecordKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Job::Session::Session",

		CanonicalName: "Session",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Job::Session::Command",

		CanonicalName: "Command",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Job::Session::Event",

		CanonicalName: "Event",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Job::Snapshot::Snapshot",

		CanonicalName: "Snapshot",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Latest::Latest",

		CanonicalName: "Latest",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Operation::AttemptPolicy::AttemptPolicy",

		CanonicalName: "AttemptPolicy",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Operation::Completion::Completion",

		CanonicalName: "Completion",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Operation::CompletionStatus::CompletionStatus",

		CanonicalName: "CompletionStatus",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Operation::Inner::Inner",

		CanonicalName: "Inner",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Operation::Metrics::Metrics",

		CanonicalName: "Metrics",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Operation::MetricsSnapshot::MetricsSnapshot",

		CanonicalName: "MetricsSnapshot",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Operation::OperationError::OperationError",

		CanonicalName: "OperationError",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Operation::OperationHandle::OperationHandle",

		CanonicalName: "OperationHandle",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Operation::Operations::Operations",

		CanonicalName: "Operations",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Operation::Outcome::Outcome",

		CanonicalName: "Outcome",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Operation::Pending::Pending",

		CanonicalName: "Pending",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Placeholder",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Operation::Registry::Registry",

		CanonicalName: "Registry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Operation::Step::Step",

		CanonicalName: "Step",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Operation::SubmitError::SubmitError",

		CanonicalName: "SubmitError",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Port::Port",

		CanonicalName: "Port",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::RequestSlab::RequestKey",

		CanonicalName: "RequestKey",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::RequestSlab::RequestSlab",

		CanonicalName: "RequestSlab",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Ring::Ring",

		CanonicalName: "Ring",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Routing::Candidate::Candidate",

		CanonicalName: "Candidate",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Routing::Contract::Contract",

		CanonicalName: "Contract",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Routing::Decision::Decision",

		CanonicalName: "Decision",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Routing::Endpoint::Endpoint",

		CanonicalName: "Endpoint",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Routing::EndpointStats::EndpointStats",

		CanonicalName: "EndpointStats",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Routing::Fidelity::Fidelity",

		CanonicalName: "Fidelity",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Routing::Health::Health",

		CanonicalName: "Health",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Routing::Kind::Kind",

		CanonicalName: "Kind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Routing::Ledger::State",

		CanonicalName: "State",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Routing::Ledger::Ledger",

		CanonicalName: "Ledger",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Routing::Observation::Observation",

		CanonicalName: "Observation",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Routing::ObservationReport::ObservationReport",

		CanonicalName: "ObservationReport",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Routing::Plan::Plan",

		CanonicalName: "Plan",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Routing::PlanReport::PlanReport",

		CanonicalName: "PlanReport",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Routing::Policy::Policy",

		CanonicalName: "Policy",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Routing::ResultKind::ResultKind",

		CanonicalName: "ResultKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Routing::Route::Route",

		CanonicalName: "Route",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Routing::Router::Router",

		CanonicalName: "Router",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Schema::Descriptor::Descriptor",

		CanonicalName: "Descriptor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Schema::DescriptorKind::DescriptorContainer",

		CanonicalName: "DescriptorContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Schema::DescriptorKind::DescriptorNotice",

		CanonicalName: "DescriptorNotice",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Schema::Mechanism::Mechanism",

		CanonicalName: "Mechanism",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Schema::Param::Param",

		CanonicalName: "Param",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Field",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Schema::Plane::Plane",

		CanonicalName: "Plane",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Schema::ReturnKind::ReturnKind",

		CanonicalName: "ReturnKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Schema::Schema::Schema",

		CanonicalName: "Schema",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Schema::SchemaSummary::SchemaSummary",

		CanonicalName: "SchemaSummary",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Schema::Signature::Parse::Step",

		CanonicalName: "Step",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Schema::Signature::Signature",

		CanonicalName: "Signature",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Scratch::Scratch",

		CanonicalName: "Scratch",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Supervisor::ChildExit::ChildExit",

		CanonicalName: "ChildExit",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Supervisor::ChildID::ChildID",

		CanonicalName: "ChildID",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Supervisor::ChildOutcome::ChildOutcome",

		CanonicalName: "ChildOutcome",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Supervisor::RestartPolicy::RestartPolicy",

		CanonicalName: "RestartPolicy",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Supervisor::Factory",

		CanonicalName: "Factory",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Supervisor::ChildRecord",

		CanonicalName: "ChildRecord",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Supervisor::Supervisor",

		CanonicalName: "Supervisor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Test::Round::Actor_Orders_Replies_And_Batches::Command",

		CanonicalName: "Command",

		NewPath: None,

		Classification: "Test_Reviewed_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Test::Round::Actor_Orders_Replies_And_Batches::Event",

		CanonicalName: "Event",

		NewPath: None,

		Classification: "Test_Reviewed_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Test::Round::Actor_Orders_Replies_And_Batches::Counter",

		CanonicalName: "Counter",

		NewPath: None,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Test::Round::Actor_Orders_Replies_And_Batches::BatchCommand",

		CanonicalName: "BatchCommand",

		NewPath: None,

		Classification: "Test_Reviewed_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Test::Round::Actor_Orders_Replies_And_Batches::BatchEvent",

		CanonicalName: "BatchEvent",

		NewPath: None,

		Classification: "Test_Reviewed_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Test::Round::Actor_Orders_Replies_And_Batches::Batcher",

		CanonicalName: "Batcher",

		NewPath: None,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Test::Round::Actor_Orders_Replies_And_Batches::Sink",

		CanonicalName: "Sink",

		NewPath: None,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Test::Round::API_Surface::Grouped_Leading::Echo",

		CanonicalName: "Echo",

		NewPath: None,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Test::Round::API_Surface::Split::Echo",

		CanonicalName: "Echo",

		NewPath: None,

		Classification: "Test_Reviewed_Severance",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Test::Round::BestEffort_Degrades_Predictably::TestError",

		CanonicalName: "TestError",

		NewPath: None,

		Classification: "Test_Reviewed_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Test::Round::Operation_Metrics_And_Retries::TransientOnly",

		CanonicalName: "TransientOnly",

		NewPath: None,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Test::Round::Operation_Metrics_And_Retries::IOBestEffort",

		CanonicalName: "IOBestEffort",

		NewPath: None,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Test::Round::Operation_Metrics_And_Retries::FixedOnly",

		CanonicalName: "FixedOnly",

		NewPath: None,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Test::Round::Operation_Support::Delivered",

		CanonicalName: "Delivered",

		NewPath: None,

		Classification: "Test_Reviewed_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Test::Round::Operation_Support::Harness",

		CanonicalName: "Harness",

		NewPath: None,

		Classification: "Test_Reviewed_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Test::Round::Operation_Support::Forward",

		CanonicalName: "Forward",

		NewPath: None,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Test::Round::Operation_Support::Completion",

		CanonicalName: "Completion",

		NewPath: None,

		Classification: "Test_Reviewed_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Test::Round::Operation_Support::Event",

		CanonicalName: "Event",

		NewPath: None,

		Classification: "Test_Reviewed_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Test::Round::Proactor_Orders_And_Batches::Completion",

		CanonicalName: "Completion",

		NewPath: None,

		Classification: "Test_Reviewed_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Test::Round::Proactor_Orders_And_Batches::Event",

		CanonicalName: "Event",

		NewPath: None,

		Classification: "Test_Reviewed_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Test::Round::Proactor_Orders_And_Batches::Collector",

		CanonicalName: "Collector",

		NewPath: None,

		Classification: "Test_Reviewed_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Test::Round::Ring_Helpers_And_Properties::Lcg",

		CanonicalName: "Lcg",

		NewPath: None,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Test::Round::Supervisor_Supervises_Children::Echo",

		CanonicalName: "Echo",

		NewPath: None,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Test::Round::Supervisor_Supervises_Children::Forward",

		CanonicalName: "Forward",

		NewPath: None,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Test::Round::Supervisor_Supervises_Children::DropMarker",

		CanonicalName: "DropMarker",

		NewPath: None,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Spatial::Carrier::CellBody::Struct",

		CanonicalName: "CarrierCellBody",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Spatial::Carrier::CellRow",

		CanonicalName: "CellRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Spatial::Query::Row::Keyed_Row::Trait",

		CanonicalName: "RowKeyed_Row",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Spatial::Query::Row::Link_Row::Trait",

		CanonicalName: "RowLink_Row",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Spatial::Query::Row::Path_Row::Trait",

		CanonicalName: "RowPath_Row",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Spatial::Reflow::Row::Trait",

		CanonicalName: "ReflowRowTrait",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Spatial::Test::Query::Support::KeyedItem::Struct",

		CanonicalName: "SupportKeyedItem",

		NewPath: None,

		Classification: "Test_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Spatial::Test::Query::Support::LinkItem::Struct",

		CanonicalName: "SupportLinkItem",

		NewPath: None,

		Classification: "Test_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Spatial::Test::Query::Support::PathItem::Struct",

		CanonicalName: "SupportPathItem",

		NewPath: None,

		Classification: "Test_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Spatial::Test::Reflow::Support::Record::Struct",

		CanonicalName: "SupportRecordRow",

		NewPath: None,

		Classification: "Test_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Build::Check::Diagnostic::Struct",

		CanonicalName: "CheckDiagnostic",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Signal_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Build::Emit::Cell_Token::Trait",

		CanonicalName: "EmitCell_Token",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Build::Freeze::Platform::Derivation::Input",

		CanonicalName: "Input",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Build::Freeze::Platform::Derivation::Flag",

		CanonicalName: "Flag",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Build::Freeze::Platform::Derivation::Output",

		CanonicalName: "Output",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Build::Freeze::Platform::Derivation::Source_Info",

		CanonicalName: "Source_Info",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Build::Freeze::Platform::Derivation::Counts",

		CanonicalName: "Counts",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Build::Freeze::Platform::Derivation::PlatformFreeze",

		CanonicalName: "PlatformFreeze",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Build::Freeze::Platform::Source::Export",

		CanonicalName: "Export",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Build::Freeze::Platform::Values::Flag",

		CanonicalName: "Flag",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Build::Freeze::Platform::Values::Token",

		CanonicalName: "Token",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Build::Freeze::Platform::Values::Parser",

		CanonicalName: "Parser",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Build::Generation::Artifact::Kind::Trait",

		CanonicalName: "ArtifactKindTrait",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Build::Generation::Artifact::Machine::Struct",

		CanonicalName: "ArtifactMachine",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Build::Generation::Effect::Apply::Outcome::Struct",

		CanonicalName: "ApplyOutcomeRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Build::Generation::Effect::Apply::Stage::Trait",

		CanonicalName: "ApplyStageTrait",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Build::Generation::Effect::Enum",

		CanonicalName: "GenerationEffect",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Build::Manifest::Report",

		CanonicalName: "Report",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Cache::FactScan::Record::Envelope",

		CanonicalName: "Envelope",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Cache::FactScan::Session::Struct",

		CanonicalName: "FactScanSession",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Cache::FactScan::Session::Inner",

		CanonicalName: "Inner",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Cache::FactScan::Session::Pending",

		CanonicalName: "Pending",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Placeholder",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Cache::FactScan::Shard::Enum::Enum",

		CanonicalName: "FactScanShard",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Cache::FactScan::Shard::Migrate::Tally",

		CanonicalName: "Tally",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Cache::FactScan::Shard::Session::Struct",

		CanonicalName: "ShardSessionRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Contract::Schema::Hole::Struct",

		CanonicalName: "SchemaHole",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Placeholder_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Contract::Schema::Member",

		CanonicalName: "Member",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Field",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Contract::Service::Resolution",

		CanonicalName: "Resolution",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Derived::Codec::Column_View",

		CanonicalName: "Column_View",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Derived::Codec::Value_View",

		CanonicalName: "Value_View",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Derived::Codec::View",

		CanonicalName: "View",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Derived::Collect::Outcome",

		CanonicalName: "Outcome",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Derived::Column::Type",

		CanonicalName: "DerivedColumn",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Field_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Derived::Compact::Decision::Reason",

		CanonicalName: "Reason",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Derived::Compact::Decision::Struct",

		CanonicalName: "CompactDecisionRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Derived::Compact::Metrics::Struct",

		CanonicalName: "CompactMetricsRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Derived::Compact::Metrics::State",

		CanonicalName: "State",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Derived::Compact::Outcome::Struct",

		CanonicalName: "CompactOutcomeRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Derived::Compact::Policy::Struct",

		CanonicalName: "CompactPolicy",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Constraint_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Derived::Compact::Usage::Struct",

		CanonicalName: "CompactUsage",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Derived::Kind::Enum",

		CanonicalName: "DerivedKindEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Derived::Kind::Subject",

		CanonicalName: "Subject",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Derived::Migration::Step::Type",

		CanonicalName: "MigrationStepType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Derived::Publish::Kind_Write",

		CanonicalName: "Kind_Write",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Derived::Read::Snapshot::Type",

		CanonicalName: "ReadSnapshotType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Derived::Repair::Outcome",

		CanonicalName: "Outcome",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Derived::Row::Type",

		CanonicalName: "DerivedRowType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Derived::Row::Body::Struct",

		CanonicalName: "RowBodyRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Derived::Row::DerivedSubject",

		CanonicalName: "DerivedSubject",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Derived::Row::DerivedContainer",

		CanonicalName: "DerivedContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Derived::Schema::Column::Type",

		CanonicalName: "SchemaColumnType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Field_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Derived::Schema::Declaration::Type",

		CanonicalName: "SchemaDeclaration",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Declaration_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Derived::Schema::Shape::Enum",

		CanonicalName: "SchemaShapeEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Derived::Value::Enum",

		CanonicalName: "DerivedValueEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Derived::View::Type",

		CanonicalName: "DerivedViewType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Flow::Fanout::Change::Struct",

		CanonicalName: "FanoutChangeRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Flow::Fanout::Type",

		CanonicalName: "FlowFanout",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Flow::Rail::Touch",

		CanonicalName: "Touch",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Flow::Reducer::External::Type",

		CanonicalName: "ReducerExternal",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Flow::Stream::Step",

		CanonicalName: "Step",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Foundation::Codec::Cursor",

		CanonicalName: "Cursor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Foundation::Discard::Counter::Struct",

		CanonicalName: "DiscardCounter",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Foundation::Discard::Reason::Struct",

		CanonicalName: "DiscardReasonRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Foundation::Discard::Scan::Struct",

		CanonicalName: "DiscardScan",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Foundation::Family::Row_Diff::Plan",

		CanonicalName: "Plan",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Foundation::Family::Row_Diff::Outcome",

		CanonicalName: "Outcome",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Foundation::Family::Snapshot::Type",

		CanonicalName: "FamilySnapshotType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Foundation::Family::Snapshot::Source",

		CanonicalName: "Source",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Foundation::Family::Snapshot::Read_State",

		CanonicalName: "Read_State",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Foundation::Family::Snapshot::Read_Scope",

		CanonicalName: "Read_Scope",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Scope",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Foundation::Replay::State::Struct",

		CanonicalName: "ReplayStateRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Foundation::Snapshot::Emit::Struct",

		CanonicalName: "SnapshotEmit",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Emanation_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Foundation::Snapshot::Type",

		CanonicalName: "FoundationSnapshotType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Foundation::Spec::Spec",

		CanonicalName: "Spec",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Inventory::Join::Surface_S2",

		CanonicalName: "Surface_S2",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Link",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Inventory::Query::Database::Store::Struct",

		CanonicalName: "DatabaseStoreRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Storage_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Inventory::Query::Database::Trait::Trait",

		CanonicalName: "QueryDatabase",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Inventory::Query::Table::Struct",

		CanonicalName: "QueryTable",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Collection_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Inventory::S2::Address::Reflow::Outcome",

		CanonicalName: "Outcome",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Inventory::Surface::Census_Row",

		CanonicalName: "Census_Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Knowledge::Carrier::Project::Outcome",

		CanonicalName: "Outcome",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Knowledge::Tree::Acc",

		CanonicalName: "Acc",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Lifecycle::Delta::Change",

		CanonicalName: "Change",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Lifecycle::Derived::Value",

		CanonicalName: "Value",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Lifecycle::State::Step::Struct",

		CanonicalName: "StateStepRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Lifecycle::Transition::Derive::Row",

		CanonicalName: "Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Projection::Column::Index",

		CanonicalName: "Index",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Projection::Listener::Delta::Struct",

		CanonicalName: "ListenerDelta",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Projection::Listener::Update",

		CanonicalName: "Update",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Projection::View::Snapshot",

		CanonicalName: "Snapshot",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Runtime::CLI::Root::Struct",

		CanonicalName: "CLIRootRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Runtime::CLI::Verb::Enum",

		CanonicalName: "CLIVerbEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Runtime::Junction::Board::Struct",

		CanonicalName: "JunctionBoard",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Runtime::Junction::Junction::Struct",

		CanonicalName: "JunctionJunction",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Runtime::Junction::Producer::Trait",

		CanonicalName: "JunctionProducer",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Runtime::Junction::State::Enum",

		CanonicalName: "JunctionStateEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Runtime::Poll::Need::Struct",

		CanonicalName: "PollNeed",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Runtime::Poll::Readiness::Struct",

		CanonicalName: "PollReadiness",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Runtime::Publish::Published::Struct",

		CanonicalName: "PublishPublished",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Shard::Enum::Enum",

		CanonicalName: "StoreShardEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Shard::Manifest::Struct",

		CanonicalName: "ShardManifest",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Shard::Verify::Mismatch",

		CanonicalName: "Mismatch",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Upstream::Contribution::Fact",

		CanonicalName: "Fact",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Upstream::ContributionExtension::ExtensionMenu",

		CanonicalName: "ExtensionMenu",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Upstream::ContributionExtension::ExtensionKeybinding",

		CanonicalName: "ExtensionKeybinding",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Upstream::ContributionExtension::ExtensionConfigurationDefault",

		CanonicalName: "ExtensionConfigurationDefault",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Upstream::ContributionExtension::ExtensionConfiguration",

		CanonicalName: "ExtensionConfiguration",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Upstream::ContributionExtension::ExtensionView",

		CanonicalName: "ExtensionView",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Upstream::ContributionExtension::ExtensionViewContainer",

		CanonicalName: "ExtensionViewContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Upstream::ContributionExtension::ExtensionLanguage",

		CanonicalName: "ExtensionLanguage",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Upstream::ContributionExtension::ExtensionGrammar",

		CanonicalName: "ExtensionGrammar",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Upstream::ContributionExtension::ExtensionTheme",

		CanonicalName: "ExtensionTheme",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Upstream::ContributionExtension::ExtensionSection",

		CanonicalName: "ExtensionSection",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Upstream::FactScan::FactScanMatch",

		CanonicalName: "FactScanMatch",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Upstream::FactSnapshot::FactSnapshotTable",

		CanonicalName: "FactSnapshotTable",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Upstream::VSCodeProtocol::Fact",

		CanonicalName: "Fact",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Upstream::VSCodeProtocolMethod::VSCodeProtocolParam",

		CanonicalName: "VSCodeProtocolParam",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Field",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Upstream::VSCodeSchema::Fact",

		CanonicalName: "Fact",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Upstream::VSCodeSchemaAPI::VSCodeSchemaAPIParam",

		CanonicalName: "VSCodeSchemaAPIParam",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Field",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Upstream::VSCodeSchemaInterface::VSCodeSchemaField",

		CanonicalName: "VSCodeSchemaField",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Field",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Upstream::VSCodeSchemaMethod::VSCodeSchemaParam",

		CanonicalName: "VSCodeSchemaParam",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Field",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Upstream::VSCodeType::VSCodeTypeMember",

		CanonicalName: "VSCodeTypeMember",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Field",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Upstream::VSCodeType::VSCodeTypeHole",

		CanonicalName: "VSCodeTypeHole",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Placeholder",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Workflow::Claim::Type",

		CanonicalName: "WorkflowClaim",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Statement_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Test::Discard::ack_with_answers_null_for_a_non_string_error_type::Other",

		CanonicalName: "Other",

		NewPath: None,

		Classification: "Test_Reviewed_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Test::Support::Runtime::Junction::Realize::Struct",

		CanonicalName: "JunctionRealize",

		NewPath: None,

		Classification: "Test_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Test::Support::Runtime::Junction::Silent::Struct",

		CanonicalName: "JunctionSilent",

		NewPath: None,

		Classification: "Test_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Test::Support::Shared::Fixture::Struct",

		CanonicalName: "SharedFixture",

		NewPath: None,

		Classification: "Test_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Style::Blank::Scan::Struct",

		CanonicalName: "BlankScan",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Style::Blank::State::Struct",

		CanonicalName: "BlankStateRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Style::Blank::TypeScript::Info::Struct",

		CanonicalName: "TypeScriptInfo",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Style::Keys::Collect::Script_Collector::Struct",

		CanonicalName: "CollectScript_Collector",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Style::Keys::Entry::Struct",

		CanonicalName: "KeysEntryRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Style::Keys::Object_Literal::Struct",

		CanonicalName: "KeysObject_Literal",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Syntactic::Carrier::SummaryBody::Struct",

		CanonicalName: "SyntacticSummaryRow",

		NewPath: Some("Substrate/Syntactic/Source/Summary/Type.rs"),

		Classification: "Removed_CarrierBody",

		Dependencies: &["SyntacticSummaryRow", "SummaryKind"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Syntactic::Carrier::SummaryRow",

		CanonicalName: "SyntacticSummaryRow",

		NewPath: Some("Substrate/Syntactic/Source/Summary/Type.rs"),

		Classification: "Removed_CarrierBody",

		Dependencies: &["SyntacticSummaryRow", "SummaryKind"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Syntactic::Fault::Enum",

		CanonicalName: "SyntacticFaultEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Syntactic::Summary::Item::Struct",

		CanonicalName: "SummaryItemRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Syntactic::Summary::Type::Struct",

		CanonicalName: "SyntacticSummaryRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Syntactic::Text::Patch::Edit::Struct",

		CanonicalName: "PatchEdit",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Syntactic::Text::Patch::Refusal::Enum",

		CanonicalName: "PatchRefusal",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Syntactic::TypeScript::Bind::Binder",

		CanonicalName: "Binder",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Syntactic::TypeScript::Emit::Fault::Enum",

		CanonicalName: "EmitFaultEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Syntactic::TypeScript::Machine::Contract::Commit::Struct",

		CanonicalName: "ContractCommit",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Syntactic::TypeScript::Machine::Contract::State::Enum",

		CanonicalName: "ContractStateEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Syntactic::TypeScript::Machine::Struct",

		CanonicalName: "TypeScriptMachine",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Syntactic::TypeScript::Model::Declare::Declaration::Struct",

		CanonicalName: "DeclareDeclaration",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Declaration_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Syntactic::TypeScript::Model::Declare::Import::Struct",

		CanonicalName: "DeclareImport",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Syntactic::TypeScript::Model::Declare::Import_Decl::Struct",

		CanonicalName: "DeclareImport_Decl",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Syntactic::TypeScript::Model::Declare::Kind::Enum",

		CanonicalName: "DeclareKindEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Syntactic::TypeScript::Model::Declare::Patch::Struct",

		CanonicalName: "DeclarePatch",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Syntactic::TypeScript::Model::Declare::Type_Decl::Struct",

		CanonicalName: "DeclareType_Decl",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Syntactic::TypeScript::Model::Declare::Type_Member::Struct",

		CanonicalName: "DeclareType_Member",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Field_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Syntactic::TypeScript::Model::Module::Section::Enum",

		CanonicalName: "ModuleSection",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Syntactic::TypeScript::Model::Module::Struct",

		CanonicalName: "ModelModule",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Namespace_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Syntactic::TypeScript::Model::Source::Struct",

		CanonicalName: "ModelSourceRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Property_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Syntactic::TypeScript::Model::Type::Enum",

		CanonicalName: "TypeScriptModelEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Syntactic::TypeScript::Model::Value::Enum",

		CanonicalName: "ModelValueEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Syntactic::TypeScript::Parse::Diagnostic::Body",

		CanonicalName: "Body",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Syntactic::TypeScript::Parse::Diagnostic::Struct",

		CanonicalName: "ParseDiagnostic",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Syntactic::TypeScript::Rewrite::Call::Argument::Collector",

		CanonicalName: "Collector",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Syntactic::TypeScript::Rewrite::Edits::Struct",

		CanonicalName: "RewriteEdits",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Syntactic::TypeScript::Rewrite::Fault::Enum",

		CanonicalName: "RewriteFaultEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Syntactic::TypeScript::Rewrite::Import_Call::Collector",

		CanonicalName: "Collector",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Syntactic::TypeScript::Rewrite::Import_Specifier::Collector",

		CanonicalName: "Collector",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Syntactic::TypeScript::Rewrite::Module::Source::Collector",

		CanonicalName: "Collector",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Syntactic::TypeScript::Validate::Capture::Struct",

		CanonicalName: "ValidateCapture",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Syntactic::TypeScript::Validate::Diagnostic::Body",

		CanonicalName: "Body",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Syntactic::TypeScript::Validate::Diagnostic::Struct",

		CanonicalName: "ValidateDiagnosticRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Syntactic::TypeScript::Validate::Report::Body",

		CanonicalName: "Body",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Syntactic::TypeScript::Validate::Report::Struct",

		CanonicalName: "ValidateReportRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Test::Library::Parse::rust_file_summarises_items_and_imports::Beta",

		CanonicalName: "Beta",

		NewPath: None,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Test::Library::Parse::rust_file_summarises_items_and_imports::Gamma",

		CanonicalName: "Gamma",

		NewPath: None,

		Classification: "Test_Reviewed_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Test::Library::Parse::rust_file_summarises_items_and_imports::Delta",

		CanonicalName: "Delta",

		NewPath: None,

		Classification: "Test_Reviewed_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Test::Library::TypeScript::ast_rewrite_pass_uses_span_edits::Collector",

		CanonicalName: "Collector",

		NewPath: None,

		Classification: "Test_Reviewed_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Test::Library::TypeScript::facade_reexports_preserve_upstream_types::Counter",

		CanonicalName: "Counter",

		NewPath: None,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Tabular::Record::Descriptor::Key_Mode::Enum",

		CanonicalName: "DescriptorKey_Mode",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Tabular::Record::Descriptor::Struct",

		CanonicalName: "RecordDescriptor",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Tabular::Storage::Open::Access::Write_Db::Struct",

		CanonicalName: "AccessWrite_Db",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Tabular::Test::JSON::Support::Failing::Struct",

		CanonicalName: "SupportFailing",

		NewPath: None,

		Classification: "Test_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Tabular::Test::Row::Support::Item::Struct",

		CanonicalName: "SupportItemRow",

		NewPath: None,

		Classification: "Test_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "TestSupport::Environment::Guard",

		CanonicalName: "Guard",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "TestSupport::Environment::Cache_Guard",

		CanonicalName: "Cache_Guard",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "TestSupport::Scratch::Temp::Guard",

		CanonicalName: "Guard",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "TestSupport::Stage::Capture::Guard::Guard",

		CanonicalName: "Guard",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Derivation::FindingContainer",

		CanonicalName: "FindingContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Derivation::FindingNotice",

		CanonicalName: "FindingNotice",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Derivation::CertificateContainer",

		CanonicalName: "CertificateContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Derivation::CertificateNotice",

		CanonicalName: "CertificateNotice",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Identity::IdentityContainer",

		CanonicalName: "IdentityContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Identity::IdentityNotice",

		CanonicalName: "IdentityNotice",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ChannelSubject",

		CanonicalName: "ChannelSubject",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::FacetKind",

		CanonicalName: "FacetKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerKind",

		CanonicalName: "ContainerKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::UniverseSubject",

		CanonicalName: "UniverseSubject",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::LawSubject",

		CanonicalName: "LawSubject",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ConnectorSubject",

		CanonicalName: "ConnectorSubject",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ProjectionSubject",

		CanonicalName: "ProjectionSubject",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::FunctionalityKind",

		CanonicalName: "FunctionalityKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::FunctionalityRegistryKind",

		CanonicalName: "FunctionalityRegistryKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::FrameworkDescriptorKind",

		CanonicalName: "FrameworkDescriptorKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Evidential::RecordKind",

		CanonicalName: "RecordKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Operational::Context::Type::ContextKind",

		CanonicalName: "ContextKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Operational::ActivationKind",

		CanonicalName: "ActivationKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Operational::InvocationKind",

		CanonicalName: "InvocationKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Operational::ReceiptKind",

		CanonicalName: "ReceiptKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Operational::CueKind",

		CanonicalName: "CueKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Operational::GuardKind",

		CanonicalName: "GuardKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Compositional::Graph::Vocabulary::Node::NodeKind",

		CanonicalName: "NodeKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Compositional::Graph::Structure::Connection::ConnectionKind",

		CanonicalName: "ConnectionKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Compositional::Graph::Structure::Cell::CellKind",

		CanonicalName: "CellKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Compositional::Graph::Structure::Port::PortKind",

		CanonicalName: "PortKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Compositional::Graph::Structure::Attribute::AttributeKind",

		CanonicalName: "AttributeKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Compositional::Graph::Structure::Connective::ConnectiveKind",

		CanonicalName: "ConnectiveKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Constructive::Requirement::Declaration::Spec::RequirementKind",

		CanonicalName: "RequirementKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Projective::ProjectionKind",

		CanonicalName: "ProjectionKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Projective::Render::Plan::ProjectionPlanKind",

		CanonicalName: "ProjectionPlanKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Projective::Render::Column::ProjectionColumnKind",

		CanonicalName: "ProjectionColumnKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Projective::Render::Cell::RenderCellKind",

		CanonicalName: "RenderCellKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Pulse::Span::SpanKind",

		CanonicalName: "SpanKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Pulse::Record::Watch::WatchKind",

		CanonicalName: "WatchKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Pulse::Capture::Ring::CaptureRingKind",

		CanonicalName: "CaptureRingKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactive::ScheduleKind",

		CanonicalName: "ScheduleKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Spatial::CellKind",

		CanonicalName: "CellKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composite::MaterialKind",

		CanonicalName: "MaterialKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composite::CoordinateKind",

		CanonicalName: "CoordinateKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composite::ProposalKind",

		CanonicalName: "ProposalKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composite::AtlasNodeKind",

		CanonicalName: "AtlasNodeKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Syntactic::Summary::Type::SummaryKind",

		CanonicalName: "SummaryKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Syntactic::Summary::Item::SummaryItemKind",

		CanonicalName: "SummaryItemKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Syntactic::TypeScript::Model::Source::SourceKind",

		CanonicalName: "SourceKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Syntactic::TypeScript::Model::Module::ModuleKind",

		CanonicalName: "ModuleKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Syntactic::TypeScript::Model::Declare::Declaration::DeclarationKind",

		CanonicalName: "DeclarationKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Syntactic::TypeScript::Model::Declare::Type_Decl::TypeDeclKind",

		CanonicalName: "TypeDeclKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Syntactic::TypeScript::Model::Declare::Type_Member::TypeMemberKind",

		CanonicalName: "TypeMemberKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Syntactic::TypeScript::Model::Declare::Patch::PatchKind",

		CanonicalName: "PatchKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Syntactic::TypeScript::Model::Declare::Import::ImportKind",

		CanonicalName: "ImportKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Syntactic::TypeScript::Model::Declare::Import_Decl::ImportDeclKind",

		CanonicalName: "ImportDeclKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Syntactic::TypeScript::Parse::Diagnostic::DiagnosticKind",

		CanonicalName: "DiagnosticKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Syntactic::TypeScript::Validate::Diagnostic::DiagnosticKind",

		CanonicalName: "DiagnosticKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Syntactic::TypeScript::Validate::Report::ReportKind",

		CanonicalName: "ReportKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Eliminate::Contract::Options::OptionsKind",

		CanonicalName: "OptionsKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Eliminate::FailureKind",

		CanonicalName: "FailureKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Factory::Declaration::DeclarationKind",

		CanonicalName: "DeclarationKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Console::TelemetrySpanKind",

		CanonicalName: "TelemetrySpanKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Console::TelemetryEventKind",

		CanonicalName: "TelemetryEventKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Console::TelemetryMetricKind",

		CanonicalName: "TelemetryMetricKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Lexical::BlockKind",

		CanonicalName: "BlockKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Lexical::DeclarationKind",

		CanonicalName: "DeclarationKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Lexical::TableKind",

		CanonicalName: "TableKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Pulse::Carrier::EntryKind",

		CanonicalName: "RecordKind",

		NewPath: None,

		Classification: "Mapped_CanonicalAlias_Schema",

		Dependencies: &["RecordKind", "Row"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Syntactic::Summary::Item::Body",

		CanonicalName: "Body",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Syntactic::Summary::Type::Body",

		CanonicalName: "Body",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Syntactic::TypeScript::Model::Declare::Declaration::Body",

		CanonicalName: "Body",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Syntactic::TypeScript::Model::Declare::Import::Body",

		CanonicalName: "Body",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Syntactic::TypeScript::Model::Declare::Import_Decl::Body",

		CanonicalName: "Body",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Syntactic::TypeScript::Model::Declare::Patch::Body",

		CanonicalName: "Body",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Syntactic::TypeScript::Model::Declare::Type_Decl::Body",

		CanonicalName: "Body",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Syntactic::TypeScript::Model::Declare::Type_Member::Body",

		CanonicalName: "Body",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Syntactic::TypeScript::Model::Module::Body",

		CanonicalName: "Body",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Syntactic::TypeScript::Model::Source::Body",

		CanonicalName: "Body",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Operational::Context::Type::Body",

		CanonicalName: "Body",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Pulse::Capture::Ring::Body",

		CanonicalName: "Body",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Pulse::Record::Watch::Body",

		CanonicalName: "Body",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Pulse::Span::Body",

		CanonicalName: "Body",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Constructive::Requirement::Declaration::Spec::Row",

		CanonicalName: "RequirementRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &["RequirementKind", "Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Factory::Declaration::Body",

		CanonicalName: "Body",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Projective::Render::Plan::Body",

		CanonicalName: "Body",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Projective::Render::Column::Body",

		CanonicalName: "Body",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Projective::Render::Cell::Body",

		CanonicalName: "Body",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Constructive::Carrier::RequirementKind",

		CanonicalName: "RequirementKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Eliminate::Carrier::OptionsKind",

		CanonicalName: "OptionsKind",

		NewPath: None,

		Classification: "Mapped_CanonicalAlias_Schema",

		Dependencies: &["OptionsKind"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Eliminate::Contract::Options::Body",

		CanonicalName: "Body",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Factory::Carrier::DeclarationKind",

		CanonicalName: "DeclarationKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Factory::Test::Support::Defaults::Struct",

		CanonicalName: "Struct",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Factory::Test::Support::Flags::Struct",

		CanonicalName: "Struct",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Environment::Vocabulary::Class",

		CanonicalName: "Class",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Environment::Vocabulary::External_Row",

		CanonicalName: "External_Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Environment::Vocabulary::Derived_Row",

		CanonicalName: "Derived_Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Identity::Dependency::Lock_Package",

		CanonicalName: "Lock_Package",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Operational::Carrier::ContextKind",

		CanonicalName: "ContextKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Projective::Carrier::ProjectionPlanKind",

		CanonicalName: "ProjectionPlanKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Projective::Carrier::ProjectionColumnKind",

		CanonicalName: "ProjectionColumnKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Projective::Carrier::RenderCellKind",

		CanonicalName: "RenderCellKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Projective::Render::Cell::Struct",

		CanonicalName: "Struct",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Pulse::Carrier::SpanKind",

		CanonicalName: "SpanKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Pulse::Carrier::WatchKind",

		CanonicalName: "WatchKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Pulse::Carrier::CaptureRingKind",

		CanonicalName: "CaptureRingKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rail::Descriptor::Ability",

		CanonicalName: "Ability",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rail::Descriptor::Guard",

		CanonicalName: "Guard",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Store::Build::Freeze::Platform::Target::Target",

		CanonicalName: "Target",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Syntactic::Test::Library::Parse::rust_file_summarises_items_and_imports::Beta",

		CanonicalName: "Beta",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Syntactic::Test::Library::Parse::rust_file_summarises_items_and_imports::Gamma",

		CanonicalName: "Gamma",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Syntactic::Test::Library::Parse::rust_file_summarises_items_and_imports::Delta",

		CanonicalName: "Delta",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Syntactic::Test::Library::TypeScript::ast_rewrite_pass_uses_span_edits::Collector",

		CanonicalName: "Collector",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Syntactic::Test::Library::TypeScript::facade_reexports_preserve_upstream_types::Counter",

		CanonicalName: "Counter",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Tabular::Query::Filter::Predicate::Operator::Enum",

		CanonicalName: "Enum",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Tabular::Query::Filter::Predicate::Term",

		CanonicalName: "Term",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Tabular::Query::Filter::Predicate::Type",

		CanonicalName: "Type",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Tabular::Record::Codec::Value::Enum",

		CanonicalName: "Enum",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Tabular::Record::Codec::Slot",

		CanonicalName: "Slot",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Tabular::Record::Codec::Row",

		CanonicalName: "Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Tabular::Record::Codec::Cursor",

		CanonicalName: "Cursor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Tabular::Record::Descriptor::Ontology::Inputs",

		CanonicalName: "Inputs",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Tabular::Record::Descriptor::Hooks",

		CanonicalName: "Hooks",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "TestSupport::Stage::Capture::RecordKind",

		CanonicalName: "RecordKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "TestSupport::Stage::Capture::RecordRow",

		CanonicalName: "RecordRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Factory::Test::Support::Defaults::SupportDefaults",

		CanonicalName: "SupportDefaults",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Factory::Test::Support::Flags::SupportFlags",

		CanonicalName: "SupportFlags",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Job::JobRecordKind",

		CanonicalName: "JobRecordKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Job::JobRecordContainer",

		CanonicalName: "JobRecordContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Job::JobRecordNotice",

		CanonicalName: "JobRecordNotice",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Job::JobSnapshotKind",

		CanonicalName: "JobSnapshotKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Job::JobSnapshotContainer",

		CanonicalName: "JobSnapshotContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Job::JobSnapshotNotice",

		CanonicalName: "JobSnapshotNotice",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Job::JobEventKind",

		CanonicalName: "JobEventKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Job::JobEventContainer",

		CanonicalName: "JobEventContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Job::JobEventNotice",

		CanonicalName: "JobEventNotice",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Operation::OperationCompletionKind",

		CanonicalName: "OperationCompletionKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Operation::OperationCompletionContainer",

		CanonicalName: "OperationCompletionContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Operation::OperationCompletionNotice",

		CanonicalName: "OperationCompletionNotice",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Operation::OperationMetricsSnapshotKind",

		CanonicalName: "OperationMetricsSnapshotKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Operation::OperationMetricsSnapshotContainer",

		CanonicalName: "OperationMetricsSnapshotContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Operation::OperationMetricsSnapshotNotice",

		CanonicalName: "OperationMetricsSnapshotNotice",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Coverage::GapEntryKind",

		CanonicalName: "GapEntryKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Coverage::GapEntryContainer",

		CanonicalName: "GapEntryContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Coverage::GapEntryNotice",

		CanonicalName: "GapEntryNotice",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Coverage::CoverageReportKind",

		CanonicalName: "CoverageReportKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Coverage::CoverageReportContainer",

		CanonicalName: "CoverageReportContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Coverage::CoverageReportNotice",

		CanonicalName: "CoverageReportNotice",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Coverage::CoveragePlanKind",

		CanonicalName: "CoveragePlanKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Coverage::CoveragePlanContainer",

		CanonicalName: "CoveragePlanContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Coverage::CoveragePlanNotice",

		CanonicalName: "CoveragePlanNotice",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Capability::RequirementKind",

		CanonicalName: "RequirementKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Capability::RequirementContainer",

		CanonicalName: "RequirementContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Capability::RequirementNotice",

		CanonicalName: "RequirementNotice",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Capability::ResolutionKind",

		CanonicalName: "ResolutionKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Capability::ResolutionContainer",

		CanonicalName: "ResolutionContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Capability::ResolutionNotice",

		CanonicalName: "ResolutionNotice",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Capability::PlanKind",

		CanonicalName: "PlanKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Capability::PlanContainer",

		CanonicalName: "PlanContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Capability::PlanNotice",

		CanonicalName: "PlanNotice",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Conformance::CheckKind",

		CanonicalName: "CheckKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Conformance::CheckContainer",

		CanonicalName: "CheckContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Conformance::CheckNotice",

		CanonicalName: "CheckNotice",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Conformance::SuiteKind",

		CanonicalName: "SuiteKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Conformance::SuiteContainer",

		CanonicalName: "SuiteContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Conformance::SuiteNotice",

		CanonicalName: "SuiteNotice",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Conformance::ReportKind",

		CanonicalName: "ReportKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Conformance::ReportContainer",

		CanonicalName: "ReportContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Conformance::ReportNotice",

		CanonicalName: "ReportNotice",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Routing::PlanReportKind",

		CanonicalName: "PlanReportKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Routing::PlanReportContainer",

		CanonicalName: "PlanReportContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Routing::PlanReportNotice",

		CanonicalName: "PlanReportNotice",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Routing::ObservationKind",

		CanonicalName: "ObservationKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Routing::ObservationContainer",

		CanonicalName: "ObservationContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Routing::ObservationNotice",

		CanonicalName: "ObservationNotice",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Routing::ObservationReportKind",

		CanonicalName: "ObservationReportKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Routing::ObservationReportContainer",

		CanonicalName: "ObservationReportContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reactor::Routing::ObservationReportNotice",

		CanonicalName: "ObservationReportNotice",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Identity::Evidence::EvidenceKind",

		CanonicalName: "EvidenceKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Identity::Evidence::EvidenceContainer",

		CanonicalName: "EvidenceContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Identity::Evidence::EvidenceNotice",

		CanonicalName: "EvidenceNotice",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Identity::Snapshot::SnapshotKind",

		CanonicalName: "SnapshotKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Identity::Snapshot::SnapshotContainer",

		CanonicalName: "SnapshotContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Identity::Snapshot::SnapshotNotice",

		CanonicalName: "SnapshotNotice",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Identity::Snapshot::Entry::EntryKind",

		CanonicalName: "EntryKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Identity::Snapshot::Entry::EntryContainer",

		CanonicalName: "EntryContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Identity::Snapshot::Entry::EntryNotice",

		CanonicalName: "EntryNotice",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Identity::Snapshot::Tree::TreeKind",

		CanonicalName: "TreeKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Identity::Snapshot::Tree::TreeContainer",

		CanonicalName: "TreeContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Identity::Snapshot::Tree::TreeNotice",

		CanonicalName: "TreeNotice",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Identity::Inventory::InventoryKind",

		CanonicalName: "InventoryKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Identity::Inventory::InventoryContainer",

		CanonicalName: "InventoryContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Identity::Inventory::InventoryNotice",

		CanonicalName: "InventoryNotice",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Identity::Inventory::Environment::EnvironmentKind",

		CanonicalName: "EnvironmentKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Identity::Inventory::Environment::EnvironmentContainer",

		CanonicalName: "EnvironmentContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Identity::Inventory::Environment::EnvironmentNotice",

		CanonicalName: "EnvironmentNotice",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Identity::Profile::ProfileKind",

		CanonicalName: "ProfileKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Identity::Profile::ProfileContainer",

		CanonicalName: "ProfileContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Identity::Profile::ProfileNotice",

		CanonicalName: "ProfileNotice",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Identity::Schema::SchemaKind",

		CanonicalName: "SchemaKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Identity::Schema::SchemaContainer",

		CanonicalName: "SchemaContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Identity::Schema::SchemaNotice",

		CanonicalName: "SchemaNotice",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Identity::Coverage::CoverageKind",

		CanonicalName: "CoverageKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Identity::Coverage::CoverageContainer",

		CanonicalName: "CoverageContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Identity::Coverage::CoverageNotice",

		CanonicalName: "CoverageNotice",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Identity::Digest::DigestKind",

		CanonicalName: "DigestKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Identity::Digest::DigestContainer",

		CanonicalName: "DigestContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Identity::Digest::DigestNotice",

		CanonicalName: "DigestNotice",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Identity::Configuration::ConfigurationKind",

		CanonicalName: "ConfigurationKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Identity::Configuration::ConfigurationContainer",

		CanonicalName: "ConfigurationContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Identity::Configuration::ConfigurationNotice",

		CanonicalName: "ConfigurationNotice",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Identity::BuildInfo::Model::BuildInfoKind",

		CanonicalName: "BuildInfoKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Identity::BuildInfo::Model::BuildInfoContainer",

		CanonicalName: "BuildInfoContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Identity::BuildInfo::Model::BuildInfoNotice",

		CanonicalName: "BuildInfoNotice",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Identity::BuildInfo::Input::BuildInfoInputKind",

		CanonicalName: "BuildInfoInputKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Identity::BuildInfo::Input::BuildInfoInputContainer",

		CanonicalName: "BuildInfoInputContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Identity::BuildInfo::Input::BuildInfoInputNotice",

		CanonicalName: "BuildInfoInputNotice",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Identity::Render::Address::RenderAddressKind",

		CanonicalName: "RenderAddressKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Identity::Render::Address::RenderAddressContainer",

		CanonicalName: "RenderAddressContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Identity::Render::Address::RenderAddressNotice",

		CanonicalName: "RenderAddressNotice",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Identity::Domain::Name::Type::DomainNameKind",

		CanonicalName: "DomainNameKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Identity::Domain::Name::Type::DomainNameContainer",

		CanonicalName: "DomainNameContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Identity::Domain::Name::Type::DomainNameNotice",

		CanonicalName: "DomainNameNotice",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Certificate::DigestRowKind",

		CanonicalName: "DigestRowKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Certificate::DigestRowContainer",

		CanonicalName: "DigestRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Certificate::DigestRowNotice",

		CanonicalName: "DigestRowNotice",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Certificate::StageKind",

		CanonicalName: "StageKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Certificate::StageContainer",

		CanonicalName: "StageContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Certificate::StageNotice",

		CanonicalName: "StageNotice",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Certificate::InvariantKind",

		CanonicalName: "InvariantKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Certificate::InvariantContainer",

		CanonicalName: "InvariantContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Certificate::InvariantNotice",

		CanonicalName: "InvariantNotice",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Certificate::ProblemKind",

		CanonicalName: "ProblemKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Certificate::ProblemContainer",

		CanonicalName: "ProblemContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Certificate::ProblemNotice",

		CanonicalName: "ProblemNotice",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Authorization::AuditKind",

		CanonicalName: "AuditKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Authorization::AuditContainer",

		CanonicalName: "AuditContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Authorization::AuditNotice",

		CanonicalName: "AuditNotice",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Authorization::OutcomeKind",

		CanonicalName: "OutcomeKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Authorization::OutcomeContainer",

		CanonicalName: "OutcomeContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Authorization::OutcomeNotice",

		CanonicalName: "OutcomeNotice",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Authorization::ManifestFactsKind",

		CanonicalName: "ManifestFactsKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Authorization::ManifestFactsContainer",

		CanonicalName: "ManifestFactsContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Authorization::ManifestFactsNotice",

		CanonicalName: "ManifestFactsNotice",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Derivation::DependencyKind",

		CanonicalName: "DependencyKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Derivation::DependencyContainer",

		CanonicalName: "DependencyContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Derivation::DependencyNotice",

		CanonicalName: "DependencyNotice",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Derivation::ArtifactKind",

		CanonicalName: "ArtifactKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Derivation::ArtifactContainer",

		CanonicalName: "ArtifactContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Derivation::ArtifactNotice",

		CanonicalName: "ArtifactNotice",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Derivation::EmittedKind",

		CanonicalName: "EmittedKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Derivation::EmittedContainer",

		CanonicalName: "EmittedContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Derivation::EmittedNotice",

		CanonicalName: "EmittedNotice",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Diagnostic::CorrelationKind",

		CanonicalName: "CorrelationKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Diagnostic::CorrelationContainer",

		CanonicalName: "CorrelationContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Diagnostic::CorrelationNotice",

		CanonicalName: "CorrelationNotice",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Diagnostic::SnapshotKind",

		CanonicalName: "SnapshotKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Diagnostic::SnapshotContainer",

		CanonicalName: "SnapshotContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Hosted::Diagnostic::SnapshotNotice",

		CanonicalName: "SnapshotNotice",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
];
