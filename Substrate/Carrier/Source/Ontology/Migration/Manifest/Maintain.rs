//! # Carrier::Ontology::Migration::Manifest::Maintain: Element/Maintain declaration shard
//!
//! ## Contract
//!
//! - Static authored migration rows for first-party type declarations owned by
//!   Element/Maintain.
//! - Rows are typed `CuratedEntry` values referencing classification groups
//!   in `Classification::GROUPS`.
//!
//! ## Limits
//!
//! - Data only; registry/validation live in Registry/Validation.
use super::super::CuratedEntry;

pub static CURATED: &[CuratedEntry::Struct] = &[
	CuratedEntry::Struct {
		ID: "AssetTables::Facts::ThemeContribution",

		CanonicalName: "ThemeContribution",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "AssetTables::Facts::ManifestExtension",

		CanonicalName: "ManifestExtension",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "AssetTables::Facts::ContributionFact",

		CanonicalName: "ContributionFact",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "AssetTables::Facts::InputFacts",

		CanonicalName: "InputFacts",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "AssetTables::Model::InputDigest",

		CanonicalName: "InputDigest",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "AssetTables::Model::MIMERow",

		CanonicalName: "MIMERow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "AssetTables::Model::ThemeRow",

		CanonicalName: "ThemeRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "AssetTables::Model::IconRow",

		CanonicalName: "IconRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "AssetTables::Model::AssetRow",

		CanonicalName: "AssetRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "AssetTables::Model::GalleryRow",

		CanonicalName: "GalleryRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "AssetTables::Model::Counts",

		CanonicalName: "Counts",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "AssetTables::Model::Finding",

		CanonicalName: "Finding",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "AssetTables::Model::Output",

		CanonicalName: "Output",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Boundary::Elements::ElementSummary::Struct",

		CanonicalName: "ElementsElementSummary",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Boundary::Report::Summary::Struct",

		CanonicalName: "ReportSummaryRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "BuildArgument::Struct",

		CanonicalName: "BuildArgument",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "BuildError::Enum",

		CanonicalName: "BuildError",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "BuildManifest::Struct",

		CanonicalName: "BuildManifest",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "BuildManifest::Meta::Struct",

		CanonicalName: "BuildManifestMeta",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "BuildTarget::Architecture::Struct",

		CanonicalName: "BuildTargetArchitecture",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Census::Report::Struct",

		CanonicalName: "CensusReportRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CLIEliminate::Struct",

		CanonicalName: "CLIEliminateCLIEliminate",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CLIEliminate::Stats::Struct",

		CanonicalName: "CLIEliminateStatsRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenContract::Contract::Facts::Upstream_Field",

		CanonicalName: "Upstream_Field",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Field",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenContract::Contract::Families::Fold::Report",

		CanonicalName: "Report",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenContract::Contract::Model::Type_Expr",

		CanonicalName: "Type_Expr",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenContract::Contract::Model::Field",

		CanonicalName: "Field",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Field",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenContract::Contract::Model::Pin",

		CanonicalName: "Pin",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenContract::Contract::Model::Type_Def",

		CanonicalName: "Type_Def",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenContract::Contract::Model::Outputs",

		CanonicalName: "Outputs",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenContract::Contract::Model::Output",

		CanonicalName: "Output",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenContract::Contract::Render::Codec",

		CanonicalName: "Codec",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenContract::Contract::Render::JSONValue",

		CanonicalName: "JSONValue",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenDTO::Derivation::DTO::Input",

		CanonicalName: "Input",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenDTO::Derivation::DTO::Rendered",

		CanonicalName: "Rendered",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenDTO::Derivation::DTO::Output",

		CanonicalName: "Output",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenDTO::Derivation::DTO::Domain",

		CanonicalName: "Domain",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Domain",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenDTO::Generator::DTO::Alias::Node::Struct",

		CanonicalName: "AliasNode",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenIdentity::Identity::Typed::Struct",

		CanonicalName: "IdentityTyped",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenIdentity::Identity::Vocabulary::Facts::KeyRow",

		CanonicalName: "KeyRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenIdentity::Identity::Vocabulary::Facts::IDRow",

		CanonicalName: "IDRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenIdentity::Identity::Vocabulary::Facts::ExtensionRow",

		CanonicalName: "ExtensionRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenIdentity::Identity::Vocabulary::Facts::ContributionFact",

		CanonicalName: "ContributionFact",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenIdentity::Identity::Vocabulary::Facts::SupplementalFact",

		CanonicalName: "SupplementalFact",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenIdentity::Identity::Vocabulary::Facts::Categories",

		CanonicalName: "Categories",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenIdentity::Identity::Vocabulary::Render::Category",

		CanonicalName: "Category",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenLanguageFeatureSurface::LanguageFeatureSurface::Derive::Pair",

		CanonicalName: "Pair",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenLanguageFeatureSurface::LanguageFeatureSurface::Derive::Struct",

		CanonicalName: "LanguageFeatureSurfaceDerive",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Emanation_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenLanguageFeatureSurface::LanguageFeatureSurface::Policy::Type",

		CanonicalName: "LanguageFeatureSurfacePolicy",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Constraint_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocol::Policy::WireOverride",

		CanonicalName: "WireOverride",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocol::Policy::LegacyWireRow",

		CanonicalName: "LegacyWireRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocol::Policy::GuardValue",

		CanonicalName: "GuardValue",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocol::Policy::GuardSetting",

		CanonicalName: "GuardSetting",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocol::Policy::ProviderIDOwnerValue",

		CanonicalName: "ProviderIDOwnerValue",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocol::Policy::ProviderIDOwnerSetting",

		CanonicalName: "ProviderIDOwnerSetting",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocol::Policy::OwnershipException",

		CanonicalName: "OwnershipException",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocol::Policy::RefreshRoute",

		CanonicalName: "RefreshRoute",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocol::Policy::RawMethodContract",

		CanonicalName: "RawMethodContract",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocol::Policy::PayloadKind",

		CanonicalName: "PayloadKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocol::Policy::PayloadShape",

		CanonicalName: "PayloadShape",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocol::Policy::WireDerivation",

		CanonicalName: "WireDerivation",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocol::Policy::Ownership",

		CanonicalName: "Ownership",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocol::Policy::Type",

		CanonicalName: "MainThreadProtocolPolicy",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Constraint_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocol::Derived",

		CanonicalName: "Derived",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocol::StockCustomer",

		CanonicalName: "StockCustomer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocol::Pool",

		CanonicalName: "Pool",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocolInference::Method_Fact",

		CanonicalName: "Method_Fact",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocolInference::WireOrigin",

		CanonicalName: "WireOrigin",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocolInference::PayloadOrigin",

		CanonicalName: "PayloadOrigin",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocolInference::Exception",

		CanonicalName: "Exception",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocolInference::Arm",

		CanonicalName: "Arm",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocolInference::Comment",

		CanonicalName: "Comment",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocolInference::MountainIndex",

		CanonicalName: "MountainIndex",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocolInference::Inference",

		CanonicalName: "Inference",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenObjectOwnership::ObjectOwnership::Families::Derived",

		CanonicalName: "Derived",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenOutput::Output::Batch::Job",

		CanonicalName: "Job",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenOutput::Output::Batch::Verbatim_Job",

		CanonicalName: "Verbatim_Job",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenProduct::Product::Struct::Struct",

		CanonicalName: "CodegenProductProduct",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenProtocol::Protocol::Policy::ProviderOverride",

		CanonicalName: "ProviderOverride",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenProtocol::Protocol::Policy::Type",

		CanonicalName: "ProtocolPolicy",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Constraint_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenProtocol::Protocol::Render::Pool",

		CanonicalName: "Pool",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenProtocol::Protocol::Render::Handler",

		CanonicalName: "Handler",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenProtocol::Protocol::Render::Method",

		CanonicalName: "Method",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenProtocol::Protocol::Render::Dispatch",

		CanonicalName: "Dispatch",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenProtocol::Protocol::Render::Gap",

		CanonicalName: "Gap",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Placeholder",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenProtocol::Protocol::Row::HandlerRow",

		CanonicalName: "HandlerRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenProtocol::Protocol::Row::MethodRow",

		CanonicalName: "MethodRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenProtocol::Protocol::Row::DispatchRow",

		CanonicalName: "DispatchRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenProtocol::Protocol::Row::GapRow",

		CanonicalName: "GapRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenProtocol::Protocol::Rows::Struct",

		CanonicalName: "ProtocolRows",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenProtocol::Protocol::Rows::Digests",

		CanonicalName: "Digests",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenServices::Services::Record::BagKey::Struct",

		CanonicalName: "RecordBagKey",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Property_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenServices::Services::Record::Derived::Struct",

		CanonicalName: "RecordDerived",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Emanation_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenServices::Services::Record::FactRef::Struct",

		CanonicalName: "RecordFactRef",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Relation_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenServices::Services::Record::Manifest::Struct",

		CanonicalName: "RecordManifest",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenServices::Services::Record::Member::Struct",

		CanonicalName: "RecordMember",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Field_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenServices::Services::Record::Row::Struct",

		CanonicalName: "RecordRowRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenServices::Services::Registry::RenderRust::Entry",

		CanonicalName: "Entry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenServices::Services::Registry::RenderRust::ServiceIdentifier",

		CanonicalName: "ServiceIdentifier",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenServices::Services::Registry::Row::Struct",

		CanonicalName: "RegistryRowRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenSkyBridgeAdapters::SkyBridgeAdapters::Parameter_Row",

		CanonicalName: "Parameter_Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenSkyBridgeAdapters::SkyBridgeAdapters::Method_Row",

		CanonicalName: "Method_Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenSkyBridgeAdapters::SkyBridgeAdapters::Protocol_Row",

		CanonicalName: "Protocol_Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenSkyBridgeAdapters::SkyBridgeAdapters::SkyLanguageFeatureProviderRowValues",

		CanonicalName: "SkyLanguageFeatureProviderRowValues",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenSync::Sync::Artefact::Struct",

		CanonicalName: "SyncArtefact",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenSync::Sync::ChannelEvent::ChannelEventBridgeRow",

		CanonicalName: "ChannelEventBridgeRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenSync::Sync::Defines::DefineKind",

		CanonicalName: "DefineKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenSync::Sync::Mirror::Request::Struct",

		CanonicalName: "MirrorRequestRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenSync::Sync::Registry::Channel::Output::Struct",

		CanonicalName: "ChannelOutputRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenSync::Sync::Registry::ChannelEvent::Binding::Struct",

		CanonicalName: "ChannelEventBinding",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Link_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenSync::Sync::Registry::ChannelEvent::Row::Struct",

		CanonicalName: "ChannelEventRowRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenSync::Sync::Run::Fn::Render_Task",

		CanonicalName: "Render_Task",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenSync::Sync::Run::Fn::Rendered",

		CanonicalName: "Rendered",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenSync::Sync::Run::Fn::Prepared",

		CanonicalName: "Prepared",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenSync::Sync::SkyChannels::SkyChannelName",

		CanonicalName: "SkyChannelName",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenSync::Sync::SkyChannels::SkyChannelRow",

		CanonicalName: "SkyChannelRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenSync::Sync::Vocabulary::Handler::ModuleSchema::Row",

		CanonicalName: "Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenSync::Sync::Vocabulary::WireOwner::Fn::Notification_Visitor",

		CanonicalName: "Notification_Visitor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenSync::Sync::Vocabulary::WireOwner::Fn::Effect_Visitor",

		CanonicalName: "Effect_Visitor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenSync::Sync::Vocabulary::WireOwner::Fn::Arm",

		CanonicalName: "Arm",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenSync::Sync::Vocabulary::WireOwner::Fn::Flat",

		CanonicalName: "Flat",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenSync::Sync::Vocabulary::WireOwner::WireRow",

		CanonicalName: "WireRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenSync::Sync::Vocabulary::WireOwner::StockRow",

		CanonicalName: "StockRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenSync::Sync::Vocabulary::WireOwner::NativeHostRow",

		CanonicalName: "NativeHostRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenSync::Sync::Vocabulary::WireOwner::NotificationRow",

		CanonicalName: "NotificationRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenSync::Sync::Vocabulary::WireOwner::Rows",

		CanonicalName: "Rows",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenTier::Output::Tier::Table::Capability::Struct",

		CanonicalName: "TableCapability",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenTier::Tier::LandTierGlobals",

		CanonicalName: "LandTierGlobals",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenTier::Tier::ImportMeta",

		CanonicalName: "ImportMeta",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenTransport::Output::Transport::Rust::Table::Struct",

		CanonicalName: "RustTable",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Collection_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Configuration::Generated::ContributionGraph::CommandRow",

		CanonicalName: "CommandRow",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Graph",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Configuration::Generated::ContributionGraph::MenuRow",

		CanonicalName: "MenuRow",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Graph",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Configuration::Generated::ContributionGraph::KeybindingRow",

		CanonicalName: "KeybindingRow",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Graph",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Configuration::Generated::ContributionGraph::ExtensionPointRow",

		CanonicalName: "ExtensionPointRow",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Graph",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Configuration::Generated::ContributionGraph::ConfigurationRow",

		CanonicalName: "ConfigurationRow",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Graph",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Configuration::Generated::ContributionGraph::ViewRow",

		CanonicalName: "ViewRow",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Graph",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Configuration::Generated::ContributionGraph::ViewContainerRow",

		CanonicalName: "ViewContainerRow",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Graph",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Configuration::Generated::ContributionGraph::ContextKeyRow",

		CanonicalName: "ContextKeyRow",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Graph",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Configuration::Generated::ContributionGraph::APIProposalRow",

		CanonicalName: "APIProposalRow",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Graph",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Configuration::Generated::ContributionGraph::ActivationEventRow",

		CanonicalName: "ActivationEventRow",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Graph",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Configuration::Generated::ContributionGraph::ExtensionDependencyRow",

		CanonicalName: "ExtensionDependencyRow",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Graph",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Configuration::Generated::ContributionGraph::LanguageRow",

		CanonicalName: "LanguageRow",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Graph",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Configuration::Generated::ContributionGraph::GrammarRow",

		CanonicalName: "GrammarRow",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Graph",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Configuration::Generated::ContributionGraph::ThemeRow",

		CanonicalName: "ThemeRow",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Graph",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Configuration::Generated::ContributionGraph::ExtensionRow",

		CanonicalName: "ExtensionRow",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Graph",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Configuration::Generated::ContributionGraph::ModuleRow",

		CanonicalName: "ModuleRow",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Graph",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Configuration::Generated::ContributionGraph::OrphanRow",

		CanonicalName: "OrphanRow",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Graph",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Configuration::Generated::ContributionGraph::PruneCandidateRow",

		CanonicalName: "PruneCandidateRow",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Graph",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Configuration::Generated::ContributionGraph::ProfileRow",

		CanonicalName: "ProfileRow",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Graph",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Configuration::Generated::ContributionGraph::GateRow",

		CanonicalName: "GateRow",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Graph",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Configuration::Generated::ContributionGraphLiveness::ProfileRow",

		CanonicalName: "ProfileRow",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Configuration::Generated::ContributionGraphLiveness::GateRow",

		CanonicalName: "GateRow",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Configuration::Generated::ContributionGraphLiveness::ProfileRowValues",

		CanonicalName: "ProfileRowValues",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::AssetTables::Derive::Input",

		CanonicalName: "Input",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::AssetTables::Derive::Domain",

		CanonicalName: "Domain",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Domain",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Contract::Decision::Struct",

		CanonicalName: "ContractDecisionRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Coordinator::Stage_Kind",

		CanonicalName: "Stage_Kind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Coordinator::Stage_Spec",

		CanonicalName: "Stage_Spec",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Coordinator::Plan",

		CanonicalName: "Plan",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Coordinator::Run_Mode",

		CanonicalName: "Run_Mode",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Coordinator::Cancel_Token",

		CanonicalName: "Cancel_Token",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Coordinator::Invocation",

		CanonicalName: "Invocation",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Coordinator::Runner",

		CanonicalName: "Runner",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Coordinator::Options",

		CanonicalName: "Options",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Coordinator::Counters",

		CanonicalName: "Counters",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Coordinator::Record_Scope",

		CanonicalName: "Record_Scope",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Scope",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Coordinator::Record_Kind",

		CanonicalName: "Record_Kind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Coordinator::Record",

		CanonicalName: "Record",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Coordinator::Event",

		CanonicalName: "Event",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Coordinator::Reject_Reason",

		CanonicalName: "Reject_Reason",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Coordinator::Stage_State",

		CanonicalName: "Stage_State",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Coordinator::Run_Outcome",

		CanonicalName: "Run_Outcome",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Coordinator::Error_Kind",

		CanonicalName: "Error_Kind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Coordinator::Run_Error",

		CanonicalName: "Run_Error",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Coordinator::Stage_View",

		CanonicalName: "Stage_View",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Coordinator::Run_View",

		CanonicalName: "Run_View",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Coordinator::Snapshot",

		CanonicalName: "Snapshot",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Coordinator::Report",

		CanonicalName: "Report",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Coordinator::Command",

		CanonicalName: "Command",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Coordinator::Run_State",

		CanonicalName: "Run_State",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Coordinator::Actor_Slot",

		CanonicalName: "Actor_Slot",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Coordinator::Forward",

		CanonicalName: "Forward",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Coordinator::Owner",

		CanonicalName: "Owner",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Coordinator::Handle",

		CanonicalName: "Handle",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Coordinator::Handle_Inner",

		CanonicalName: "Handle_Inner",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Coordinator::Tests::Gate",

		CanonicalName: "Gate",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Driver::CLI::Compile::Compile_Wind::Fingerprint",

		CanonicalName: "Fingerprint",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Driver::CLI::Environment::Test_Build::Contract",

		CanonicalName: "Contract",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Driver::CLI::Environment::Test_Build::Descriptor",

		CanonicalName: "Descriptor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Driver::CLI::Producer::Rest_Producer::Struct",

		CanonicalName: "ProducerRest_Producer",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Driver::CLI::Stage::Prepare::Reuse",

		CanonicalName: "Reuse",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Driver::CLI::Stage::Prepare::Tests::Temp",

		CanonicalName: "Temp",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Driver::Export::Contract::Context::Struct",

		CanonicalName: "ContractContextRowType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Context_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Driver::Infer::Contract::Context::Struct",

		CanonicalName: "ContractContextRowType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Context_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Driver::Procedure::Handler::Type",

		CanonicalName: "ProcedureHandlerType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Driver::Procedure::Outcome::Struct",

		CanonicalName: "ProcedureOutcomeRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Driver::Procedure::Settle::Struct",

		CanonicalName: "ProcedureSettle",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Driver::Substitute::Contract::Context::Struct",

		CanonicalName: "ContractContextRowType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Context_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Driver::Verify::Body::Struct",

		CanonicalName: "VerifyBodyRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Driver::Verify::IPC::Struct",

		CanonicalName: "VerifyIPC",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Driver::Verify::Manifest::Struct",

		CanonicalName: "VerifyManifestRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Driver::Verify::Resources::Struct",

		CanonicalName: "VerifyResources",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Order::Pipeline",

		CanonicalName: "Pipeline",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Composite",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Order::Finding",

		CanonicalName: "Finding",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Order::Dependency",

		CanonicalName: "Dependency",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Order::Producer_Node",

		CanonicalName: "Producer_Node",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Order::Stage",

		CanonicalName: "Stage",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Order::Graph",

		CanonicalName: "Graph",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Graph",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Order::Stage_Declaration",

		CanonicalName: "Stage_Declaration",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Declaration",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Package::Cache::Prune_Report",

		CanonicalName: "Prune_Report",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Package::Cache::Shape",

		CanonicalName: "Shape",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Package::Checksum::Checksum_Row",

		CanonicalName: "Checksum_Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Package::Checksum::Checksum_Entry",

		CanonicalName: "Checksum_Entry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Package::Checksum::Parse_Result",

		CanonicalName: "Parse_Result",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Package::CLI::Verb::Enum",

		CanonicalName: "CLIVerbEnumType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Package::Copy::Stats",

		CanonicalName: "Stats",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Package::Digest::Copy_File",

		CanonicalName: "Copy_File",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Package::Digest::Copy_Plan",

		CanonicalName: "Copy_Plan",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Package::Emit::Outcome",

		CanonicalName: "Outcome",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Package::Probe::Tests::Temp",

		CanonicalName: "Temp",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Package::Probe::Probe_Outcome",

		CanonicalName: "Probe_Outcome",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Package::Schema::Plan_Metadata",

		CanonicalName: "Plan_Metadata",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Package::Schema::Counts",

		CanonicalName: "Counts",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Package::Schema::Executable_Metadata",

		CanonicalName: "Executable_Metadata",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Package::Schema::Executable_Facts",

		CanonicalName: "Executable_Facts",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Package::Schema::Node_Metadata",

		CanonicalName: "Node_Metadata",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Package::Schema::Node_Facts",

		CanonicalName: "Node_Facts",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Package::Schema::Test_Runtime_Metadata",

		CanonicalName: "Test_Runtime_Metadata",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Package::Schema::Test_Certificate_Metadata",

		CanonicalName: "Test_Certificate_Metadata",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Package::Schema::Test_Metadata",

		CanonicalName: "Test_Metadata",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Package::Schema::Package_Manifest",

		CanonicalName: "Package_Manifest",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Package::Schema::Package_Source",

		CanonicalName: "Package_Source",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Package::Schema::File_Stamp",

		CanonicalName: "File_Stamp",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Package::Schema::Verify_Identity",

		CanonicalName: "Verify_Identity",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Package::Schema::Verify_Counts",

		CanonicalName: "Verify_Counts",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Package::Schema::Verify_Hash_Check",

		CanonicalName: "Verify_Hash_Check",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Package::Schema::Verify_Sums",

		CanonicalName: "Verify_Sums",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Package::Schema::Verify_Report",

		CanonicalName: "Verify_Report",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Package::Schema::Ledger_Identity",

		CanonicalName: "Ledger_Identity",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Package::Schema::Ledger_Sums",

		CanonicalName: "Ledger_Sums",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Package::Schema::Ledger_Row",

		CanonicalName: "Ledger_Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Package::Schema::Ledger",

		CanonicalName: "Ledger",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Package::Stage::Request",

		CanonicalName: "Request",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Package::Stage::Outcome",

		CanonicalName: "Outcome",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Package::Stage::Copy_Decision",

		CanonicalName: "Copy_Decision",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Package::Stage::Stage_Decision",

		CanonicalName: "Stage_Decision",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Package::Stage::Materialized",

		CanonicalName: "Materialized",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Package::Tests::Temp",

		CanonicalName: "Temp",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Pipeline::Tests::Environment_Guard",

		CanonicalName: "Environment_Guard",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Pipeline::Tests::Temp",

		CanonicalName: "Temp",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Pipeline::Stage",

		CanonicalName: "Stage",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Pipeline::Selection",

		CanonicalName: "Selection",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Composite",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Pipeline::Status",

		CanonicalName: "Status",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Pipeline::Stage_Result",

		CanonicalName: "Stage_Result",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Pipeline::Stage_Outcome",

		CanonicalName: "Stage_Outcome",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Pipeline::Report",

		CanonicalName: "Report",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Resolution::Host::Resolution::Struct",

		CanonicalName: "HostResolution",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Resolution::Plan::Struct",

		CanonicalName: "ResolutionPlanRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Resolution::Plan::Context",

		CanonicalName: "Context",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Context",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Resolution::Profile_Descriptor::Invariants::Host_Facts",

		CanonicalName: "Host_Facts",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Resolution::Profile_Descriptor::Descriptor",

		CanonicalName: "Descriptor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Resolution::Route::Table::Overlay::Struct",

		CanonicalName: "TableOverlayRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Resolution::Route::Table::Overlay_Row::Struct",

		CanonicalName: "TableOverlay_Row",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Resolution::Route::Table::Preset::Struct",

		CanonicalName: "TablePreset",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Resolution::Route::Table::Profile::Struct",

		CanonicalName: "TableProfile",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Resolution::Route::Table::Route_Row::Struct",

		CanonicalName: "TableRoute_Row",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Resolution::Route::Table::Tables::Struct",

		CanonicalName: "TableTables",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Resolution::Variant::Resolution::Resolution::Struct",

		CanonicalName: "ResolutionResolutionRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Transaction::Bundle::Cache::Marker::File_Row",

		CanonicalName: "File_Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Transaction::Bundle::Cache::Marker::Marker",

		CanonicalName: "Marker",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Transaction::Bundle::Cache::Run::Context",

		CanonicalName: "Context",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Context",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Transaction::Bundle::Cache::Run::Decision",

		CanonicalName: "Decision",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Transaction::Bundle::Cache::Tests::Temp",

		CanonicalName: "Temp",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Transaction::Bundle::Contract::Handoff::Struct",

		CanonicalName: "ContractHandoff",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Transaction::Bundle::Contract::Request::Struct",

		CanonicalName: "ContractRequestRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Transaction::Frontend::Marker::Marker",

		CanonicalName: "Marker",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Transaction::Frontend::Run::Context",

		CanonicalName: "Context",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Context",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Transaction::Frontend::Run::Decision",

		CanonicalName: "Decision",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Transaction::Frontend::Tests::Temp",

		CanonicalName: "Temp",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Transaction::Guard::Struct",

		CanonicalName: "TransactionGuard",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Constraint_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Transaction::Lock::Guard::Struct",

		CanonicalName: "LockGuardRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Constraint_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Watch::Batch",

		CanonicalName: "Batch",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Watch::Stage_Work",

		CanonicalName: "Stage_Work",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Watch::Plan",

		CanonicalName: "Plan",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Watch::Report",

		CanonicalName: "Report",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Watch::Pump_Outcome",

		CanonicalName: "Pump_Outcome",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Watch::Loop",

		CanonicalName: "Loop",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::CLI::Build::Argument::Struct",

		CanonicalName: "BuildArgumentRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Field_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::CLI::Build::Verb::Enum",

		CanonicalName: "BuildVerbEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::CLI::Root::Struct",

		CanonicalName: "CLIRootRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::CLI::Run::Contract::Argument::Struct",

		CanonicalName: "ContractArgumentRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Field_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::CLI::Run::Contract::Verb::Enum",

		CanonicalName: "ContractVerbEnumType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::CLI::Run::Generate::ContributionGraph::Verb::Enum",

		CanonicalName: "ContributionGraphVerbEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::CLI::Run::Generate::Derivations::Verb::Enum",

		CanonicalName: "DerivationsVerbEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::CLI::Verb::Enum",

		CanonicalName: "CLIVerbEnumType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Codegen::Engine::All::Plan::Declaration",

		CanonicalName: "Declaration",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Declaration",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Codegen::Engine::Verb::Enum",

		CanonicalName: "EngineVerbEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::CommandWire::Derive::Input",

		CanonicalName: "Input",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::CommandWire::Derive::Domain",

		CanonicalName: "Domain",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Domain",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::CommandWire::Facts::Variant",

		CanonicalName: "Variant",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::CommandWire::Model::WireRow",

		CanonicalName: "WireRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::CommandWire::Model::Table",

		CanonicalName: "Table",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::CommandWire::Model::Output",

		CanonicalName: "Output",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::CommandWire::Render::Table_Spec",

		CanonicalName: "Table_Spec",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Configuration::Profile::CLI::Inspect::Resolve::JSON::Document",

		CanonicalName: "Document",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Configuration::Profile::CLI::Inspect::Resolve::Model::Struct",

		CanonicalName: "ResolveModelRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Configuration::Profile::Struct",

		CanonicalName: "ConfigurationProfileRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Configuration::Workbench::Feature::Struct",

		CanonicalName: "WorkbenchFeatureRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Configuration::Workbench::Struct",

		CanonicalName: "ConfigurationWorkbench",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Configuration::Struct",

		CanonicalName: "MaintainConfigurationRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::ContributionGraph::Compute::ComputedFinding",

		CanonicalName: "ComputedFinding",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::ContributionGraph::Compute::Computed",

		CanonicalName: "Computed",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::ContributionGraph::Compute::CommandAccum",

		CanonicalName: "CommandAccum",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::ContributionGraph::Compute::SourceModule",

		CanonicalName: "SourceModule",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Namespace",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::ContributionGraph::Compute::ConfigAccum",

		CanonicalName: "ConfigurationAccum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_FullWord",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::ContributionGraph::DCE::Plan::Row",

		CanonicalName: "Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::ContributionGraph::DCE::Plan::Plan",

		CanonicalName: "Plan",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::ContributionGraph::Derive::Input",

		CanonicalName: "Input",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::ContributionGraph::Derive::Domain",

		CanonicalName: "Domain",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Domain",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::ContributionGraph::Liveness::ProfileRow",

		CanonicalName: "ProfileRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Derivation::Catalog::Entry",

		CanonicalName: "Entry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Derivation::Catalog::Behavior",

		CanonicalName: "Behavior",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Derivation::Catalog::Test::Capture_Guard",

		CanonicalName: "Capture_Guard",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Derivation::Catalog::Test::ZeroDomain",

		CanonicalName: "ZeroDomain",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Domain",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Derivation::Catalog::Test::ZeroInput",

		CanonicalName: "ZeroInput",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Derivation::Catalog::Test::ZeroOutput",

		CanonicalName: "ZeroOutput",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Derivation::Catalog::Test::DriftDomain",

		CanonicalName: "DriftDomain",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Domain",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Derivation::Catalog::Test::DriftInput",

		CanonicalName: "DriftInput",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Derivation::Catalog::Test::DriftOutput",

		CanonicalName: "DriftOutput",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Derivation::Catalog::Test::OpaqueDomain",

		CanonicalName: "OpaqueDomain",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Domain",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Derivation::Catalog::Test::ConditionalDomain",

		CanonicalName: "ConditionalDomain",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Domain",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Derivation::Catalog::Test::ConditionalInput",

		CanonicalName: "ConditionalInput",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Derivation::Catalog::Test::Temp",

		CanonicalName: "Temp",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Derivation::Catalog::Test::FileArtifactDomain",

		CanonicalName: "FileArtifactDomain",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Domain",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Derivation::Catalog::Test::FileArtifactInput",

		CanonicalName: "FileArtifactInput",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Derivation::Catalog::Test::FileArtifactOutput",

		CanonicalName: "FileArtifactOutput",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Derivation::Conformance::Input",

		CanonicalName: "Input",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Derivation::Conformance::Output",

		CanonicalName: "Output",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Derivation::Conformance::Manifest",

		CanonicalName: "Manifest",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Derivation::Conformance::Report_Summary",

		CanonicalName: "Report_Summary",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Derivation::Conformance::Counts",

		CanonicalName: "Counts",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Derivation::Conformance::Certificate_Row",

		CanonicalName: "Certificate_Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Derivation::Conformance::Evidence",

		CanonicalName: "Evidence",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Derivation::Conformance::Domain",

		CanonicalName: "Domain",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Domain",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Derivation::KnowledgeDCE::Input",

		CanonicalName: "Input",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Derivation::KnowledgeDCE::Invariant",

		CanonicalName: "Invariant",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Derivation::KnowledgeDCE::Stage",

		CanonicalName: "Stage",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Derivation::KnowledgeDCE::Texts",

		CanonicalName: "Texts",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Derivation::KnowledgeDCE::Services",

		CanonicalName: "Services",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Derivation::KnowledgeDCE::Output",

		CanonicalName: "Output",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Derivation::KnowledgeDCE::Domain",

		CanonicalName: "Domain",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Domain",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Derivation::ReactorDescriptors::Input",

		CanonicalName: "Input",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Derivation::ReactorDescriptors::Argument",

		CanonicalName: "Argument",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Field",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Derivation::ReactorDescriptors::Row",

		CanonicalName: "Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Derivation::ReactorDescriptors::Table",

		CanonicalName: "Table",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Derivation::ReactorDescriptors::Output",

		CanonicalName: "Output",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Derivation::ReactorDescriptors::Domain",

		CanonicalName: "Domain",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Domain",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Derivation::ReactorDescriptors::Table_Kind",

		CanonicalName: "Table_Kind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Derivation::ReactorDescriptors::Channel_Entry",

		CanonicalName: "Channel_Entry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Derivation::ReactorDescriptors::Source_Arg",

		CanonicalName: "Source_Argument",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_FullWord",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Derivation::ReactorDescriptors::Source_Row",

		CanonicalName: "Source_Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Derivation::ReactorDescriptors::Table_Facts",

		CanonicalName: "Table_Facts",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Derivation::RestFacts::Input",

		CanonicalName: "Input",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Derivation::RestFacts::Output",

		CanonicalName: "Output",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Derivation::RestFacts::Domain",

		CanonicalName: "Domain",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Domain",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Derivation::ServiceGraph::Domain",

		CanonicalName: "Domain",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Domain",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Derivation::Session::Kind",

		CanonicalName: "Kind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Derivation::Session::Reply",

		CanonicalName: "Reply",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Derivation::Session::Options",

		CanonicalName: "Options",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Derivation::Session::Counters",

		CanonicalName: "Counters",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Derivation::Session::Record_Kind",

		CanonicalName: "Record_Kind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Derivation::Session::Record",

		CanonicalName: "Record",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Derivation::Session::Event",

		CanonicalName: "Event",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Derivation::Session::Snapshot",

		CanonicalName: "Snapshot",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Derivation::Session::Flight_Key",

		CanonicalName: "Flight_Key",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Derivation::Session::Engine",

		CanonicalName: "Engine",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Derivation::Session::Handle",

		CanonicalName: "Handle",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Derivation::Session::Handle_Inner",

		CanonicalName: "Handle_Inner",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Derivation::TestBuild::Input",

		CanonicalName: "Input",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Derivation::TestBuild::Output",

		CanonicalName: "Output",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Derivation::TestBuild::Domain",

		CanonicalName: "Domain",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Domain",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::FeatureConformance::Compute::FeatureState",

		CanonicalName: "FeatureState",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::FeatureConformance::Derive::Input",

		CanonicalName: "Input",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::FeatureConformance::Derive::Domain",

		CanonicalName: "Domain",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Domain",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::FeatureConformance::Facts::Feature",

		CanonicalName: "Feature",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::FeatureConformance::Facts::Capability",

		CanonicalName: "Capability",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::FeatureConformance::Facts::SnapshotFeature",

		CanonicalName: "SnapshotFeature",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::FeatureConformance::Facts::Hook",

		CanonicalName: "Hook",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::FeatureConformance::Facts::Snapshot",

		CanonicalName: "Snapshot",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::FeatureConformance::Facts::Struct",

		CanonicalName: "FeatureConformanceFactsRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::FeatureConformance::Fork::Finding",

		CanonicalName: "Finding",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::FeatureConformance::Model::Plan",

		CanonicalName: "Plan",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::FeatureConformance::Model::Flavor",

		CanonicalName: "Flavor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::FeatureConformance::Model::ProfileRow",

		CanonicalName: "ProfileRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::FeatureConformance::Model::AssignmentRow",

		CanonicalName: "AssignmentRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::FeatureConformance::Model::ProfileAssignment",

		CanonicalName: "ProfileAssignment",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::FeatureConformance::Model::CellRow",

		CanonicalName: "CellRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::FeatureConformance::Model::FeatureRow",

		CanonicalName: "FeatureRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::FeatureConformance::Model::CapabilityRow",

		CanonicalName: "CapabilityRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::FeatureConformance::Model::OmissionRow",

		CanonicalName: "OmissionRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::FeatureConformance::Model::ParityRow",

		CanonicalName: "ParityRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::FeatureConformance::Model::RegressionRow",

		CanonicalName: "RegressionRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::FeatureConformance::Model::InvariantRow",

		CanonicalName: "InvariantRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::FeatureConformance::Model::FindingRow",

		CanonicalName: "FindingRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::FeatureConformance::Model::CountsRow",

		CanonicalName: "CountsRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::FeatureConformance::Model::Matrix",

		CanonicalName: "Matrix",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::FeatureConformance::Model::BaselineCell",

		CanonicalName: "BaselineCell",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::FeatureConformance::Model::Baseline",

		CanonicalName: "Baseline",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::FeatureCore::Derive::Input",

		CanonicalName: "Input",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::FeatureCore::Derive::Domain",

		CanonicalName: "Domain",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Domain",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::FeatureCore::ProfileSurfaces::CapabilityResolution",

		CanonicalName: "CapabilityResolution",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::FeatureCore::ProfileSurfaces::ProfileRow",

		CanonicalName: "ProfileRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::FeatureCore::ProfileSurfaces::VariantRow",

		CanonicalName: "VariantRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::FeatureCore::ProfileSurfaces::Matrix",

		CanonicalName: "Matrix",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::FeatureCore::Render::String_Pool",

		CanonicalName: "String_Pool",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::FeatureCore::ServicePlan::Row",

		CanonicalName: "Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::FeatureMatrix::Derive::Input",

		CanonicalName: "Input",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::FeatureMatrix::Derive::Domain",

		CanonicalName: "Domain",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Domain",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::FeatureMatrix::Matrix::FeatureGateRow",

		CanonicalName: "FeatureGateRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::FeatureMatrix::Matrix::KnowledgeRow",

		CanonicalName: "KnowledgeRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::FeatureMatrix::Matrix::InvariantRow",

		CanonicalName: "InvariantRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::FeatureMatrix::Matrix::GapRow",

		CanonicalName: "GapRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::FeatureMatrix::Matrix::CountsRow",

		CanonicalName: "CountsRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::FeatureMatrix::Matrix::Matrix",

		CanonicalName: "Matrix",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Gate::Check::Surface::Build_Environment_Read_Check::Row",

		CanonicalName: "Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Gate::Check::Surface::Build_Environment_Read_Check::Raw_Read_Report",

		CanonicalName: "Raw_Read_Report",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Gate::Checks::Check",

		CanonicalName: "Check",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Gate::Generation::Discover::Generation_Discovered::Struct",

		CanonicalName: "DiscoverGeneration_Discovered",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Gate::Incremental::Run_Result",

		CanonicalName: "Run_Result",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Gate::Incremental::Selected",

		CanonicalName: "Selected",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Gate::Outcome::Struct",

		CanonicalName: "GateOutcomeRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Gate::Stage::Decision",

		CanonicalName: "Decision",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Inventory::Row::Struct",

		CanonicalName: "InventoryRowRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::KnowledgeDCE::Check::Freshness",

		CanonicalName: "Freshness",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::KnowledgeDCE::Decide::DeadBranch",

		CanonicalName: "DeadBranch",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::KnowledgeDCE::Decide::InvalidTier",

		CanonicalName: "InvalidTier",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::KnowledgeDCE::Decide::Decision",

		CanonicalName: "Decision",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::KnowledgeDCE::Decide::VariantDecision",

		CanonicalName: "VariantDecision",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::KnowledgeDCE::Decide::Decisions",

		CanonicalName: "Decisions",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::KnowledgeDCE::Derive::Derived",

		CanonicalName: "Derived",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::KnowledgeDCE::Graph::Capability",

		CanonicalName: "Capability",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::KnowledgeDCE::Graph::GraphOverlay",

		CanonicalName: "GraphOverlay",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Graph",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::KnowledgeDCE::Graph::GraphFacts",

		CanonicalName: "GraphFacts",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Graph",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::KnowledgeDCE::Graph::Graph",

		CanonicalName: "Graph",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Graph",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::KnowledgeDCE::Ingest::Ingested",

		CanonicalName: "Ingested",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::KnowledgeDCE::Rows::Node",

		CanonicalName: "Node",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::KnowledgeDCE::Run::Options",

		CanonicalName: "Options",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::KnowledgeDCE::Run::Stage",

		CanonicalName: "Stage",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::KnowledgeDCE::Run::Texts",

		CanonicalName: "Texts",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::KnowledgeDCE::Run::Paths",

		CanonicalName: "Paths",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::KnowledgeDCE::Run::Written",

		CanonicalName: "Written",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::KnowledgeDCE::Run::RunOutcome",

		CanonicalName: "RunOutcome",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::KnowledgeDCE::Services::ServicesOutcome",

		CanonicalName: "ServicesOutcome",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::KnowledgeDCE::Validate::Invariant",

		CanonicalName: "Invariant",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::KnowledgeDCE::Values::Descriptor",

		CanonicalName: "Descriptor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::KnowledgeDCE::Values::TierRow",

		CanonicalName: "TierRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::KnowledgeDCE::Values::DefineRow",

		CanonicalName: "DefineRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::KnowledgeDCE::Values::Overlay",

		CanonicalName: "Overlay",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::KnowledgeDCE::Values::Facts",

		CanonicalName: "Facts",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::KnowledgeDCE::Values::Values",

		CanonicalName: "Values",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::LanguageAssociations::Derive::Input",

		CanonicalName: "Input",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::LanguageAssociations::Derive::Domain",

		CanonicalName: "Domain",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Domain",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Ownership::Domain::Domain",

		CanonicalName: "Domain",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Domain",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Ownership::Domain::Input",

		CanonicalName: "Input",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Ownership::Manifest::Entry",

		CanonicalName: "Entry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Ownership::Manifest::Manifest",

		CanonicalName: "Manifest",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Ownership::Manifest::Test::Fixture",

		CanonicalName: "Fixture",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Ownership::Model::Producer",

		CanonicalName: "Producer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Ownership::Model::Artifact",

		CanonicalName: "Artifact",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Ownership::Model::Finding",

		CanonicalName: "Finding",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Ownership::Model::Map",

		CanonicalName: "Map",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Ownership::Ratchet::Entry",

		CanonicalName: "Entry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Ownership::Size::Allowance::Allowance",

		CanonicalName: "Allowance",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Ownership::Size::Model::Category",

		CanonicalName: "Category",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Ownership::Size::Model::Entry",

		CanonicalName: "Entry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Ownership::Size::Model::Baseline_Entry",

		CanonicalName: "Baseline_Entry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Ownership::Size::Model::Baseline",

		CanonicalName: "Baseline",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Ownership::Size::Model::Finding",

		CanonicalName: "Finding",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Ownership::Size::Model::Report",

		CanonicalName: "Report",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Ownership::Size::Tests::Fixture",

		CanonicalName: "Fixture",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Ownership::Tests::Fixture",

		CanonicalName: "Fixture",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Performance::Metrics::Budget::Row",

		CanonicalName: "Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Performance::Metrics::Budget::Result_Row",

		CanonicalName: "Result_Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Performance::Metrics::Certificate::Certificate_Row",

		CanonicalName: "Certificate_Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Performance::Metrics::Certificate::Row",

		CanonicalName: "Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Performance::Metrics::Certificate::Event",

		CanonicalName: "Event",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Performance::Metrics::Certificate::Collector",

		CanonicalName: "Collector",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Performance::Metrics::Package::Row",

		CanonicalName: "Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Performance::Metrics::Package::Collector",

		CanonicalName: "Collector",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Performance::Metrics::Side_Pass::Row",

		CanonicalName: "Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Performance::Metrics::Stage_Row",

		CanonicalName: "Stage_Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Performance::Metrics::Stage_Cache_Counts",

		CanonicalName: "Stage_Cache_Counts",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Performance::Metrics::Stage_Outcome_Row",

		CanonicalName: "Stage_Outcome_Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Performance::Metrics::Pipeline_Savings",

		CanonicalName: "Pipeline_Savings",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Performance::Metrics::Pipeline_Stage_Row",

		CanonicalName: "Pipeline_Stage_Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Performance::Metrics::Pipeline_Row",

		CanonicalName: "Pipeline_Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Performance::Metrics::Cache_Row",

		CanonicalName: "Cache_Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Performance::Metrics::Cache_Layout_Row",

		CanonicalName: "Cache_Layout_Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Performance::Metrics::Cache_Shard_Row",

		CanonicalName: "Cache_Shard_Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Performance::Metrics::Scan_Row",

		CanonicalName: "Scan_Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Performance::Metrics::Fact_Row",

		CanonicalName: "Fact_Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Performance::Metrics::Impact_Selection",

		CanonicalName: "Impact_Selection",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Performance::Metrics::Selection",

		CanonicalName: "Selection",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Performance::Metrics::Selection_Row",

		CanonicalName: "Selection_Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Performance::Metrics::Test_Selection",

		CanonicalName: "Test_Selection",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Performance::Metrics::Outcome_Stage_Row",

		CanonicalName: "Outcome_Stage_Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Performance::Metrics::Shard_Root_Row",

		CanonicalName: "Shard_Root_Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Performance::Metrics::Shard_Provenance_Row",

		CanonicalName: "Shard_Provenance_Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Performance::Metrics::Certificate_Outcome_Row",

		CanonicalName: "Certificate_Outcome_Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Performance::Metrics::Verification_Row",

		CanonicalName: "Verification_Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Performance::Metrics::Lane_Row",

		CanonicalName: "Lane_Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Performance::Metrics::Execution_Row",

		CanonicalName: "Execution_Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Performance::Metrics::Fanout_Row",

		CanonicalName: "Fanout_Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Performance::Metrics::Report",

		CanonicalName: "Report",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Performance::Metrics::Sample",

		CanonicalName: "Sample",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Performance::Metrics::Stage_Accumulator",

		CanonicalName: "Stage_Accumulator",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Performance::Trace::OTLP_Span",

		CanonicalName: "OTLP_Span",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Policy::Cargo::Struct",

		CanonicalName: "PolicyCargo",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Policy::Dangerous::Struct",

		CanonicalName: "PolicyDangerous",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Policy::Mode::Enum",

		CanonicalName: "PolicyModeEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Policy::NPM::Struct",

		CanonicalName: "PolicyNPM",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Policy::Python::Struct",

		CanonicalName: "PolicyPython",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Policy::Registry::Struct",

		CanonicalName: "PolicyRegistry",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Registry_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Policy::Scope::Discover::Support::Walk::Fences::Struct",

		CanonicalName: "WalkFences",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Policy::Scope::Struct",

		CanonicalName: "PolicyScopeRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Scope_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Policy::Verify::Struct",

		CanonicalName: "PolicyVerify",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Policy::Struct",

		CanonicalName: "MaintainPolicy",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Constraint_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Provenance::Check::Kind",

		CanonicalName: "Kind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Provenance::Check::Finding",

		CanonicalName: "Finding",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Provenance::Check::Spec",

		CanonicalName: "Spec",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Provenance::Check::Schema_Probe",

		CanonicalName: "Schema_Probe",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Provenance::Check::Coverage",

		CanonicalName: "Coverage",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Provenance::Check::Test::Temp",

		CanonicalName: "Temp",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Provenance::Domain::Domain",

		CanonicalName: "Domain",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Domain",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Provenance::Domain::Input",

		CanonicalName: "Input",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Provenance::Run::Outcome",

		CanonicalName: "Outcome",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Provenance::Run::Run_Result",

		CanonicalName: "Run_Result",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Provenance::Shard::Shard_Result",

		CanonicalName: "Shard_Result",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Regenerate::Checkpoint::Digests",

		CanonicalName: "Digests",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Regenerate::Stage::Enum",

		CanonicalName: "RegenerateStageEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Registry::Ledger::Artifact::Struct",

		CanonicalName: "LedgerArtifactRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Registry::Ledger::Finding::Struct",

		CanonicalName: "LedgerFindingRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Registry::Ledger::Owner::Struct",

		CanonicalName: "LedgerOwnerRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Registry::Ledger::Row::Struct",

		CanonicalName: "LedgerRowRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Registry::Ledger::Struct",

		CanonicalName: "RegistryLedgerRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Storage_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Registry::Projection::Test::Temp",

		CanonicalName: "Temp",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Registry::Codegen_Verb",

		CanonicalName: "Codegen_Verb",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Registry::Gate",

		CanonicalName: "Gate",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Registry::Validator",

		CanonicalName: "Validator",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Script::Contract::Action::Enum",

		CanonicalName: "ContractActionEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Script::Contract::Verb::Enum",

		CanonicalName: "ContractVerbEnumType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Template::Docs::Verify::Outcome",

		CanonicalName: "Outcome",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Template::Profiles::Resolve::Resolved",

		CanonicalName: "Resolved",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Template::Profiles::Source::Pairing",

		CanonicalName: "Pairing",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Test::Cache::Defer_Maintenance_Scope",

		CanonicalName: "Defer_Maintenance_Scope",

		NewPath: None,

		Classification: "Test_Reviewed_Scope",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Test::Impact::Request",

		CanonicalName: "Request",

		NewPath: None,

		Classification: "Test_Reviewed_Message",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Test::Impact::Mode",

		CanonicalName: "Mode",

		NewPath: None,

		Classification: "Test_Reviewed_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Test::Impact::Kind",

		CanonicalName: "Kind",

		NewPath: None,

		Classification: "Test_Reviewed_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Test::Impact::Suite",

		CanonicalName: "Suite",

		NewPath: None,

		Classification: "Test_Reviewed_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Test::Impact::Plan",

		CanonicalName: "Plan",

		NewPath: None,

		Classification: "Test_Reviewed_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Test::Impact::Summary",

		CanonicalName: "Summary",

		NewPath: None,

		Classification: "Test_Reviewed_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Tools::Derive::TauriSurfaceInput",

		CanonicalName: "TauriSurfaceInput",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Tools::Derive::RenderedFile",

		CanonicalName: "RenderedFile",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Tools::Derive::TauriSurfaceOutput",

		CanonicalName: "TauriSurfaceOutput",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Tools::Derive::TauriSurfaceDomain",

		CanonicalName: "TauriSurfaceDomain",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Domain",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Tools::Derive::BuildConfigInput",

		CanonicalName: "BuildConfigurationInput",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Emanation_FullWord",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Tools::Derive::BuildConfigOutput",

		CanonicalName: "BuildConfigurationOutput",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Emanation_FullWord",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Tools::Derive::BuildConfigDomain",

		CanonicalName: "BuildConfigurationDomain",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Domain_FullWord",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Tools::Derive::NLSInput",

		CanonicalName: "NLSInput",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Tools::Derive::NLSOutput",

		CanonicalName: "NLSOutput",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Tools::Derive::NLSDomain",

		CanonicalName: "NLSDomain",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Domain",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Tools::TauriPatchBoundary::Fork",

		CanonicalName: "Fork",

		NewPath: None,

		Classification: "Reviewed_Unchanged_BoundaryContainer",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::Verb::Enum",

		CanonicalName: "TauriSurfaceVerbEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::CapabilityPolicy",

		CanonicalName: "CapabilityPolicy",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::RemotePolicy",

		CanonicalName: "RemotePolicy",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::Descriptor",

		CanonicalName: "Descriptor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::Capability",

		CanonicalName: "Capability",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::HandlerEntry",

		CanonicalName: "HandlerEntry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::RegisteredCommand",

		CanonicalName: "RegisteredCommand",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::CommandDefinition",

		CanonicalName: "CommandDefinition",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::ParsedPermissions",

		CanonicalName: "ParsedPermissions",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::PermissionReference",

		CanonicalName: "PermissionReference",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Relation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::PermissionCatalog",

		CanonicalName: "PermissionCatalog",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::ClassifiedPermission",

		CanonicalName: "ClassifiedPermission",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::RedundantGrant",

		CanonicalName: "RedundantGrant",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::PermissionValidation",

		CanonicalName: "PermissionValidation",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::MIMERow",

		CanonicalName: "MIMERow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::Artifacts",

		CanonicalName: "Artifacts",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::ProfileProjection",

		CanonicalName: "ProfileProjection",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::ProfileSurface",

		CanonicalName: "ProfileSurface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::ProfileManifestRow",

		CanonicalName: "ProfileManifestRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::Validation",

		CanonicalName: "Validation",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::Collector",

		CanonicalName: "Collector",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::ManifestArtifact",

		CanonicalName: "ManifestArtifact",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::SurfaceManifest",

		CanonicalName: "SurfaceManifest",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Tools::Verb",

		CanonicalName: "Verb",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Update::Contract::Verb::Enum",

		CanonicalName: "ContractVerbEnumType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Update::Inventory::Require::Binary::Struct",

		CanonicalName: "RequireBinary",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Update::Inventory::Require::Kind::Enum",

		CanonicalName: "RequireKindEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Update::Inventory::Require::Package::Struct",

		CanonicalName: "RequirePackage",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Group_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Update::Inventory::Require::Status::Struct",

		CanonicalName: "RequireStatusRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Update::Inventory::Require::Struct",

		CanonicalName: "InventoryRequire",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Update::Planning::Plan::Model::Action::Enum",

		CanonicalName: "ModelActionEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Update::Planning::Plan::Model::Intent::Enum",

		CanonicalName: "ModelIntent",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Update::Planning::Plan::Model::Note::Struct",

		CanonicalName: "ModelNote",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Update::Planning::Plan::Model::Refusal::Struct",

		CanonicalName: "ModelRefusal",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Update::Planning::Plan::Run::Outcome::Struct",

		CanonicalName: "RunOutcomeRowType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Update::Planning::Plan::Struct",

		CanonicalName: "PlanningPlanRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Certificate::Outcome_Cache",

		CanonicalName: "Outcome_Cache",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Certificate::Test::Temp",

		CanonicalName: "Temp",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Check::Acronym_Naming::Counts",

		CanonicalName: "Counts",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Check::Acronym_Naming::Baseline_Sets",

		CanonicalName: "Baseline_Sets",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Check::BBTree_Adoption::Exception",

		CanonicalName: "Exception",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Check::BBTree_Adoption::Hit",

		CanonicalName: "Hit",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Check::Container_Catalog::CatalogRow",

		CanonicalName: "CatalogRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Check::Container_Ownership::OwnershipRow",

		CanonicalName: "OwnershipRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Check::Container_Placeholder::PlaceholderRow",

		CanonicalName: "PlaceholderRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Placeholder",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Check::Container_Scan::SourceFile",

		CanonicalName: "SourceFile",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Check::Defines::Client_Tree",

		CanonicalName: "Client_Tree",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Check::Duplicate_Guard::Brace_Scan",

		CanonicalName: "Brace_Scan",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Check::Environment_Registry::Hand_List_Rule",

		CanonicalName: "Hand_List_Rule",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Check::Execution_Spawn::Scanned",

		CanonicalName: "Scanned",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Check::Execution_Spawn::Visitor",

		CanonicalName: "Visitor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Check::Generator_Scripts::Script_Class",

		CanonicalName: "Script_Class",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Check::Hand_Defined::Allowed",

		CanonicalName: "Allowed",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Check::Inventory_Drift::Canonical_Shape",

		CanonicalName: "Canonical_Shape",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Check::JSON_Boundary::Class",

		CanonicalName: "Class",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Check::JSON_Boundary::Rule",

		CanonicalName: "Rule",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Check::Ontology_Classification::ClassificationRow",

		CanonicalName: "ClassificationRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Check::Oxc_Facade::Counts",

		CanonicalName: "Counts",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Check::Provenance::Generated_Finding",

		CanonicalName: "Generated_Finding",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Check::Provenance::Generated_Scan",

		CanonicalName: "Generated_Scan",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Check::Readiness_Literals::Legacy_File",

		CanonicalName: "Legacy_File",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Check::Shared_Framework::Ratchet_Language",

		CanonicalName: "Ratchet_Language",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Check::Shared_Framework::Ratchet_Rule",

		CanonicalName: "Ratchet_Rule",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Check::Shared_Framework::Collect",

		CanonicalName: "Collect",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Check::Shared_Framework::Ratchet_Local",

		CanonicalName: "Ratchet_Local",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Check::Silent_Failure::Rule",

		CanonicalName: "Rule",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Check::Silent_Failure::Finding",

		CanonicalName: "Finding",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Check::Silent_Failure::Scan_Result",

		CanonicalName: "Scan_Result",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Check::Silent_Failure::Comment_Info",

		CanonicalName: "Comment_Info",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Check::Silent_Failure::Catch_Class",

		CanonicalName: "Catch_Class",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Check::Silent_Failure::Scanned_File",

		CanonicalName: "Scanned_File",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Check::Silent_Failure::Scanned_Rust_File",

		CanonicalName: "Scanned_Rust_File",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Check::Silent_Failure::Baseline_Site",

		CanonicalName: "Baseline_Site",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Check::Silent_Failure::Baseline_Data",

		CanonicalName: "Baseline_Data",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Check::Silent_Failure::Silent_TypeScript_Visitor",

		CanonicalName: "Silent_TypeScript_Visitor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Check::Test_Applicability::Summary",

		CanonicalName: "Summary",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Derivation::Fact_Inventory",

		CanonicalName: "Fact_Inventory",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Derivation::Certificate_Report",

		CanonicalName: "Certificate_Report",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Derivation::Matrix_Report",

		CanonicalName: "Matrix_Report",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Derivation::Provider",

		CanonicalName: "Provider",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Derivation::Shared_Provider",

		CanonicalName: "Shared_Provider",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Impact::Cross::Edge",

		CanonicalName: "Edge",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Link",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Impact::Graph::Node_Kind",

		CanonicalName: "Node_Kind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Impact::Graph::Relation",

		CanonicalName: "Relation",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Relation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Impact::Graph::Row",

		CanonicalName: "Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Impact::Graph::Graph",

		CanonicalName: "Graph",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Graph",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Impact::Graph::Entry_Kind",

		CanonicalName: "Entry_Kind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Impact::Graph::Entry",

		CanonicalName: "Entry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Impact::Graph::Declared",

		CanonicalName: "Declared",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Graph",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Impact::Persist::Outcome",

		CanonicalName: "Outcome",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Impact::Persist::Cursor",

		CanonicalName: "Cursor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Impact::Query",

		CanonicalName: "Query",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Impact::Closure",

		CanonicalName: "Closure",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Incremental::Bypass_Guard",

		CanonicalName: "Bypass_Guard",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Incremental::Bypass_Scope",

		CanonicalName: "Bypass_Scope",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Scope",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Incremental::Session",

		CanonicalName: "Session",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Incremental::Verdict",

		CanonicalName: "Verdict",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Incremental::Outcome_Row",

		CanonicalName: "Outcome_Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Incremental::Prune_Namespace_Row",

		CanonicalName: "Prune_Namespace_Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Incremental::Prune_Report",

		CanonicalName: "Prune_Report",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Proactor::Report",

		CanonicalName: "Report",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Proactor::Lane",

		CanonicalName: "Lane",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Proactor::Runner",

		CanonicalName: "Runner",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Proactor::Options",

		CanonicalName: "Options",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Proactor::Counters",

		CanonicalName: "Counters",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Proactor::Record_Kind",

		CanonicalName: "Record_Kind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Proactor::Record",

		CanonicalName: "Record",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Proactor::Event",

		CanonicalName: "Event",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Proactor::Lane_Counts",

		CanonicalName: "Lane_Counts",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Proactor::In_Flight_View",

		CanonicalName: "In_Flight_View",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Proactor::Snapshot",

		CanonicalName: "Snapshot",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Proactor::Command",

		CanonicalName: "Command",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Proactor::Flight",

		CanonicalName: "Flight",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Proactor::Flight_Key",

		CanonicalName: "Flight_Key",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Proactor::Actor_Slot",

		CanonicalName: "Actor_Slot",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Proactor::Forward",

		CanonicalName: "Forward",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Proactor::Owner",

		CanonicalName: "Owner",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Proactor::Handle",

		CanonicalName: "Handle",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Proactor::Handle_Inner",

		CanonicalName: "Handle_Inner",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Proactor::Tests::Gate",

		CanonicalName: "Gate",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Registry::Checker",

		CanonicalName: "Checker",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Select::Request",

		CanonicalName: "Request",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Select::Mode",

		CanonicalName: "Mode",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Select::Selected",

		CanonicalName: "Selected",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Select::Owner_Hit",

		CanonicalName: "Owner_Hit",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Select::Plan",

		CanonicalName: "Plan",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Select::Entry_Kind",

		CanonicalName: "Entry_Kind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Select::Entry",

		CanonicalName: "Entry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Select::Declared_Input",

		CanonicalName: "Declared_Input",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Select::Accum",

		CanonicalName: "Accum",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Settled",

		CanonicalName: "Settled",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ConfigurationCore::Binary::Notarize::MacOS::Struct",

		CanonicalName: "NotarizeMacOS",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ConfigurationCore::Binary::Notarize::Struct",

		CanonicalName: "BinaryNotarize",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ConfigurationCore::Binary::Sign::Linux::Struct",

		CanonicalName: "SignLinux",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ConfigurationCore::Binary::Sign::MacOS::Struct",

		CanonicalName: "SignMacOSRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ConfigurationCore::Binary::Sign::Windows::Struct",

		CanonicalName: "SignWindows",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ConfigurationCore::Binary::Sign::Struct",

		CanonicalName: "BinarySign",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ConfigurationCore::Binary::Updater::Struct",

		CanonicalName: "BinaryUpdater",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ConfigurationCore::Binary::Struct",

		CanonicalName: "ConfigurationCoreBinary",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ConfigurationCore::CLI::Struct",

		CanonicalName: "ConfigurationCoreCLI",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ConfigurationCore::Environment::Info::Struct",

		CanonicalName: "EnvironmentInfo",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ConfigurationCore::Environment::Inventory::Struct",

		CanonicalName: "EnvironmentInventory",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ConfigurationCore::Feature::Struct",

		CanonicalName: "ConfigurationCoreFeature",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ConfigurationCore::Output::Format::Enum",

		CanonicalName: "OutputFormat",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ConfigurationCore::Template::Struct",

		CanonicalName: "ConfigurationCoreTemplate",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ContributionGraph::Facts::ManifestMenu",

		CanonicalName: "ManifestMenu",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ContributionGraph::Facts::ManifestKeybinding",

		CanonicalName: "ManifestKeybinding",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ContributionGraph::Facts::ManifestConfiguration",

		CanonicalName: "ManifestConfiguration",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ContributionGraph::Facts::ManifestView",

		CanonicalName: "ManifestView",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ContributionGraph::Facts::ManifestViewContainer",

		CanonicalName: "ManifestViewContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ContributionGraph::Facts::ManifestLanguage",

		CanonicalName: "ManifestLanguage",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ContributionGraph::Facts::ManifestGrammar",

		CanonicalName: "ManifestGrammar",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ContributionGraph::Facts::ManifestTheme",

		CanonicalName: "ManifestTheme",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ContributionGraph::Facts::ManifestSection",

		CanonicalName: "ManifestSection",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ContributionGraph::Facts::ManifestExtension",

		CanonicalName: "ManifestExtension",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ContributionGraph::Facts::SourceConfigurationKey",

		CanonicalName: "SourceConfigurationKey",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ContributionGraph::Facts::SourceView",

		CanonicalName: "SourceView",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ContributionGraph::Facts::SourceViewContainer",

		CanonicalName: "SourceViewContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ContributionGraph::Facts::SourceContextKey",

		CanonicalName: "SourceContextKey",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ContributionGraph::Facts::SourceAPIProposal",

		CanonicalName: "SourceAPIProposal",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ContributionGraph::Facts::SourceWorkbenchModule",

		CanonicalName: "SourceWorkbenchModule",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Namespace",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ContributionGraph::Facts::ContributionFact",

		CanonicalName: "ContributionFact",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ContributionGraph::Facts::InputFacts",

		CanonicalName: "InputFacts",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ContributionGraph::Model::ProfileLiveness",

		CanonicalName: "ProfileLiveness",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ContributionGraph::Model::GraphFinding",

		CanonicalName: "GraphFinding",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ContributionGraph::Model::GateDefinition",

		CanonicalName: "GateDefinition",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ContributionGraph::Model::InputDigest",

		CanonicalName: "InputDigest",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ContributionGraph::Model::Orphan",

		CanonicalName: "Orphan",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ContributionGraph::Model::PruneCandidate",

		CanonicalName: "PruneCandidate",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ContributionGraph::Model::Edge",

		CanonicalName: "Edge",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Link",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ContributionGraph::Model::CommandNode",

		CanonicalName: "CommandNode",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ContributionGraph::Model::MenuNode",

		CanonicalName: "MenuNode",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ContributionGraph::Model::KeybindingNode",

		CanonicalName: "KeybindingNode",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ContributionGraph::Model::ExtensionPointNode",

		CanonicalName: "ExtensionPointNode",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ContributionGraph::Model::ConfigurationNode",

		CanonicalName: "ConfigurationNode",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ContributionGraph::Model::ViewNode",

		CanonicalName: "ViewNode",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ContributionGraph::Model::ViewContainerNode",

		CanonicalName: "ViewContainerNode",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ContributionGraph::Model::ContextKeyNode",

		CanonicalName: "ContextKeyNode",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ContributionGraph::Model::APIProposalNode",

		CanonicalName: "APIProposalNode",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ContributionGraph::Model::ActivationEventNode",

		CanonicalName: "ActivationEventNode",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ContributionGraph::Model::ExtensionDependencyNode",

		CanonicalName: "ExtensionDependencyNode",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ContributionGraph::Model::LanguageNode",

		CanonicalName: "LanguageNode",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ContributionGraph::Model::GrammarNode",

		CanonicalName: "GrammarNode",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ContributionGraph::Model::ThemeNode",

		CanonicalName: "ThemeNode",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ContributionGraph::Model::ExtensionNode",

		CanonicalName: "ExtensionNode",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ContributionGraph::Model::ModuleNode",

		CanonicalName: "ModuleNode",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ContributionGraph::Model::Counts",

		CanonicalName: "Counts",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ContributionGraph::Model::Graph",

		CanonicalName: "Graph",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Graph",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DecisionPolicy::Derive::Input",

		CanonicalName: "Input",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DecisionPolicy::Derive::Domain",

		CanonicalName: "Domain",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Domain",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DecisionPolicy::Model::Decision",

		CanonicalName: "Decision",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DecisionPolicy::Model::Summary",

		CanonicalName: "Summary",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DecisionPolicy::Model::Finding",

		CanonicalName: "Finding",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DecisionPolicy::Model::Output",

		CanonicalName: "Output",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Derive::Command::Extract::Extractor::Struct",

		CanonicalName: "ExtractExtractorRowType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Derive::Command::Project::Contribution::Struct",

		CanonicalName: "ProjectContribution",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Derive::Command::Project::Extraction::Struct",

		CanonicalName: "ProjectExtraction",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Derive::Command::Project::Registration::Struct",

		CanonicalName: "ProjectRegistration",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Derive::Define::Project::Row::Struct",

		CanonicalName: "ProjectRowRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Derive::Diff::Extract::Contract::Found::Struct",

		CanonicalName: "ContractFound",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Derive::Diff::Extract::Read::Extractor::Struct",

		CanonicalName: "ReadExtractorRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Derive::Diff::Project::Realization::Struct",

		CanonicalName: "ProjectRealization",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Derive::Diff::Project::Receipt::Struct",

		CanonicalName: "ProjectReceiptRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Derive::IPC::Extract::Extractor::Struct",

		CanonicalName: "ExtractExtractorRowType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Derive::IPC::Extract::Request::Struct",

		CanonicalName: "ExtractRequestRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Derive::IPC::Project::Cancellation::Struct",

		CanonicalName: "ProjectCancellation",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Derive::IPC::Project::Operation::Struct",

		CanonicalName: "ProjectOperationRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Derive::IPC::Project::Outcome::Struct",

		CanonicalName: "ProjectOutcomeRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Derive::IPC::Project::Parameter::Struct",

		CanonicalName: "ProjectParameter",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Field_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Derive::Registration::Extract::Extractor::Struct",

		CanonicalName: "ExtractExtractorRowType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Derive::Registration::Extract::Found::Struct",

		CanonicalName: "ExtractFoundRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Derive::Registration::Project::Receipt::Struct",

		CanonicalName: "ProjectReceiptRowType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Derive::Registration::Project::Service::Struct",

		CanonicalName: "ProjectService",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Derive::Relay::Check::Report::Struct",

		CanonicalName: "CheckReportRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Derive::Relay::Check::Vocabulary::Struct",

		CanonicalName: "CheckVocabulary",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Semantic_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Derive::Relay::Record::Claim::Struct",

		CanonicalName: "RecordClaim",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Statement_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Derive::Relay::Record::Entry::Struct",

		CanonicalName: "RecordEntryRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Derive::Relay::Record::Table::Extractor::Struct",

		CanonicalName: "TableExtractorRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Derive::Relay::Record::Table::Struct",

		CanonicalName: "RecordTable",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Collection_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Derive::Relay::Source::MainContext::Struct",

		CanonicalName: "SourceMainContext",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Context_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Derive::Relay::Source::Routes::Literals::Struct",

		CanonicalName: "RoutesLiterals",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveChannel::Channel::Extract::Aliases::Collector",

		CanonicalName: "Collector",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveChannel::Channel::Extract::Relay::RelayExtractor::Struct",

		CanonicalName: "RelayRelayExtractor",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveChannel::Channel::Extract::Table::Struct",

		CanonicalName: "ExtractTable",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Collection_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveChannel::Channel::Project::Alias::Struct",

		CanonicalName: "ProjectAlias",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveChannel::Channel::Project::Call::Struct",

		CanonicalName: "ProjectCall",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveChannel::Channel::Project::Event::Struct",

		CanonicalName: "ProjectEventRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveChannel::Channel::Project::Predicate::Struct",

		CanonicalName: "ProjectPredicateRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveChannel::Channel::Project::Relay::Struct",

		CanonicalName: "ProjectRelay",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveChannel::Channel::Project::Route::Struct",

		CanonicalName: "ProjectRoute",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Channel_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveChannel::Channel::Project::Swallow::Struct",

		CanonicalName: "ProjectSwallow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveChannel::Channel::Project::Tier::Struct",

		CanonicalName: "ProjectTier",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveChannel::Channel::Route::Artefact",

		CanonicalName: "Artefact",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveDiscard::Discard::Extract::Collector::Struct",

		CanonicalName: "ExtractCollector",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveDiscard::Discard::Project::Record::Struct",

		CanonicalName: "ProjectRecordRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveDTO::DTO::Manifest::Allow::Struct",

		CanonicalName: "ManifestAllow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveDTO::DTO::Manifest::Classification::Struct",

		CanonicalName: "ManifestClassification",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveDTO::DTO::Manifest::Family::Struct",

		CanonicalName: "ManifestFamilyRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveDTO::DTO::Manifest::Family_Manifest::Struct",

		CanonicalName: "ManifestFamily_Manifest",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveDTO::DTO::Manifest::Mapped::Struct",

		CanonicalName: "ManifestMapped",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveDTO::DTO::Manifest::Outputs::Struct",

		CanonicalName: "ManifestOutputs",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveDTO::DTO::Manifest::Pending::Struct",

		CanonicalName: "ManifestPending",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Placeholder_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveDTO::DTO::Model::Family_Model::Struct",

		CanonicalName: "ModelFamily_Model",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveDTO::DTO::Model::Field_Model::Struct",

		CanonicalName: "ModelField_Model",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveDTO::DTO::Model::Item_Kind::Enum",

		CanonicalName: "ModelItem_Kind",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveDTO::DTO::Model::Item_Model::Struct",

		CanonicalName: "ModelItem_Model",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveDTO::DTO::Model::Mountain_Item::Struct",

		CanonicalName: "ModelMountain_Item",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveDTO::DTO::Model::Project::Struct",

		CanonicalName: "ModelProject",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Emanation_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveDTO::DTO::Model::Ts_Shape::Enum",

		CanonicalName: "ModelTs_Shape",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveDTO::DTO::Model::Variant_Model::Struct",

		CanonicalName: "ModelVariant_Model",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveDTO::DTO::Parse::Macro_Wire_Variants::List",

		CanonicalName: "List",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveDTO::DTO::Raw::Raw_Family::Struct",

		CanonicalName: "RawRaw_Family",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveDTO::DTO::Raw::Raw_Field::Struct",

		CanonicalName: "RawRaw_Field",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Field_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveDTO::DTO::Raw::Raw_Item::Struct",

		CanonicalName: "RawRaw_Item",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveDTO::DTO::Raw::Raw_Type::Enum",

		CanonicalName: "RawRaw_Type",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveDTO::DTO::Raw::Raw_Variant::Struct",

		CanonicalName: "RawRaw_Variant",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveDTO::DTO::Raw::Serde_Info::Struct",

		CanonicalName: "RawSerde_Info",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveDTO::DTO::Raw::Wire_Pair::Struct",

		CanonicalName: "RawWire_Pair",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveEditor::Editor::Extract::Contract::Found::Struct",

		CanonicalName: "ContractFound",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveEditor::Editor::Extract::Contract::Request::Struct",

		CanonicalName: "ContractRequestRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveEditor::Editor::Extract::Contract::Site::Enum",

		CanonicalName: "ContractSite",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveEditor::Editor::Extract::Import::Binding::Struct",

		CanonicalName: "ImportBinding",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Link_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveEditor::Editor::Extract::Import::Bindings::Struct",

		CanonicalName: "ImportBindings",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveEditor::Editor::Extract::Import::Export::Struct",

		CanonicalName: "ImportExport",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveEditor::Editor::Extract::Import::Exports::Struct",

		CanonicalName: "ImportExports",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveEditor::Editor::Extract::Import::Import::Struct",

		CanonicalName: "ImportImport",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveEditor::Editor::Extract::Import::Imports::Struct",

		CanonicalName: "ImportImports",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveEditor::Editor::Extract::Import::Kind::Enum",

		CanonicalName: "ImportKindEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveEditor::Editor::Extract::Import::Probe::Struct",

		CanonicalName: "ImportProbe",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveEditor::Editor::Extract::Import::Reexport::Struct",

		CanonicalName: "ImportReexport",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveEditor::Editor::Extract::Import::Usage::Struct",

		CanonicalName: "ImportUsage",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveEditor::Editor::Extract::Import::Usage::Collector",

		CanonicalName: "Collector",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveEditor::Editor::Extract::Projection::Attempt::and",

		CanonicalName: "and",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveEditor::Editor::Extract::Projection::Extractor::Struct",

		CanonicalName: "ProjectionExtractor",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveEditor::Editor::Extract::Projection::Pending::Struct",

		CanonicalName: "ProjectionPending",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Placeholder_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveEditor::Editor::Extract::Projection::PendingParameter::Struct",

		CanonicalName: "ProjectionPendingParameter",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Field_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveEditor::Editor::Lower::Contract::Refusal::Struct",

		CanonicalName: "ContractRefusal",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveEditor::Editor::Lower::Contract::Scope::Struct",

		CanonicalName: "ContractScopeRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Scope_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveEditor::Editor::Parse::Visit::Trait",

		CanonicalName: "ParseVisit",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveEditor::Editor::Project::Contract::Diagnostic::Struct",

		CanonicalName: "ContractDiagnostic",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Signal_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveEditor::Editor::Project::Contract::Fingerprint::Struct",

		CanonicalName: "ContractFingerprint",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveEditor::Editor::Project::Contract::GeneratorIdentity::Struct",

		CanonicalName: "ContractGeneratorIdentity",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveEditor::Editor::Project::Contract::Module::Struct",

		CanonicalName: "ContractModule",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Namespace_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveEditor::Editor::Project::Contract::Projection::Struct",

		CanonicalName: "ContractProjection",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Emanation_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveEditor::Editor::Project::Contract::SourceIdentity::Struct",

		CanonicalName: "ContractSourceIdentity",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveEditor::Editor::Project::Contract::Span::Struct",

		CanonicalName: "ContractSpan",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveEditor::Editor::Project::Expression::Arithmetic::Enum",

		CanonicalName: "ExpressionArithmetic",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveEditor::Editor::Project::Expression::Comparison::Enum",

		CanonicalName: "ExpressionComparison",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveEditor::Editor::Project::Expression::Expression::Enum",

		CanonicalName: "ExpressionExpression",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveEditor::Editor::Project::Expression::Instruction::Enum",

		CanonicalName: "ExpressionInstruction",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveEditor::Editor::Project::Expression::Intrinsic::Enum",

		CanonicalName: "ExpressionIntrinsic",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveEditor::Editor::Project::Expression::Logic::Enum",

		CanonicalName: "ExpressionLogic",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveEditor::Editor::Project::Model::Field::Struct",

		CanonicalName: "ModelField",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Field_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveEditor::Editor::Project::Model::Operation::Struct",

		CanonicalName: "ModelOperationRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveEditor::Editor::Project::Model::OperationKind::Enum",

		CanonicalName: "ModelOperationKind",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveEditor::Editor::Project::Model::Parameter::Struct",

		CanonicalName: "ModelParameter",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Field_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveEditor::Editor::Project::Model::RecordField::Struct",

		CanonicalName: "ModelRecordField",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Field_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveEditor::Editor::Project::Model::Service::Struct",

		CanonicalName: "ModelService",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveEditor::Editor::Project::Model::Type::Struct",

		CanonicalName: "ProjectModelRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveEditor::Editor::Project::Model::Variant::Struct",

		CanonicalName: "ModelVariant",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveFactKeys::FactKeys::Compute::Artifacts",

		CanonicalName: "Artifacts",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveFactKeys::FactKeys::Domain::Input",

		CanonicalName: "Input",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveFactKeys::FactKeys::Domain::Output",

		CanonicalName: "Output",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveFactKeys::FactKeys::Domain::Domain",

		CanonicalName: "Domain",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Domain",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveFactKeys::FactKeys::LanguageFeatureChannels::Collector",

		CanonicalName: "Collector",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveHandler::Handler::Extract::Record::Collector::Struct",

		CanonicalName: "RecordCollector",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveHandler::Handler::Extract::Record::Wires::Struct",

		CanonicalName: "RecordWires",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveHandler::Handler::Project::Call::Struct",

		CanonicalName: "ProjectCall",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveHandler::Handler::Project::Handler::Struct",

		CanonicalName: "ProjectHandlerRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveReverse::Reverse::Extract::Row::BindingGroup::Struct",

		CanonicalName: "RowBindingGroup",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Group_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveReverse::Reverse::Extract::Row::BindingRow::Struct",

		CanonicalName: "RowBindingRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveReverse::Reverse::Extract::Row::KeyGroup::Struct",

		CanonicalName: "RowKeyGroup",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Group_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveReverse::Reverse::Extract::Row::KindGroup::Struct",

		CanonicalName: "RowKindGroup",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Group_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveReverse::Reverse::Extract::Row::KindRow::Struct",

		CanonicalName: "RowKindRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveReverse::Reverse::Extract::Row::LegacyGroup::Struct",

		CanonicalName: "RowLegacyGroup",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Group_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveReverse::Reverse::Project::Derived::Struct::Struct",

		CanonicalName: "ProjectDerived",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Emanation_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveReverse::Reverse::Project::Policy::Binding::Struct",

		CanonicalName: "PolicyBinding",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Link_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveReverse::Reverse::Project::Policy::Kind::Struct",

		CanonicalName: "PolicyKindRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveReverse::Reverse::Project::Policy::Struct::Struct",

		CanonicalName: "ProjectPolicy",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Constraint_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveReverse::Reverse::Project::Protocol::Proxy::Struct",

		CanonicalName: "ProtocolProxy",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveReverse::Reverse::Project::Protocol::Shape::Struct",

		CanonicalName: "ProtocolShapeRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveReverse::Reverse::Project::Protocol::Struct::Struct",

		CanonicalName: "ProjectProtocol",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveReverse::Reverse::Project::Route::Fact::Struct",

		CanonicalName: "RouteFact",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveReverse::Reverse::Project::Route::Struct::Struct",

		CanonicalName: "ProjectRoute",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Channel_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveReverse::Reverse::Protocol::Struct::Struct",

		CanonicalName: "ReverseProtocolRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveReverse::Reverse::Sender::Call::Struct",

		CanonicalName: "SenderCall",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveReverse::Reverse::Sender::Found::Struct",

		CanonicalName: "SenderFound",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveReverse::Reverse::Sender::Patterns::Struct",

		CanonicalName: "SenderPatterns",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveRuntime::Runtime::Project::Entry::Struct",

		CanonicalName: "ProjectEntryRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveRuntime::Runtime::Project::Resolution::Struct",

		CanonicalName: "ProjectResolution",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveSkyChannel::SkyChannel::Extract::Emit::Collect::Collect_Consts::RawCollector",

		CanonicalName: "RawCollector",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveSkyChannel::SkyChannel::Extract::Emit::Collect::Collect_Tuples::RawCollector",

		CanonicalName: "RawCollector",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveSkyChannel::SkyChannel::Extract::Emit::Rust::RustCollector::Struct",

		CanonicalName: "RustRustCollector",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveSkyChannel::SkyChannel::Extract::Emit::Suffix::Collect_Suffixes::LiteralCollector",

		CanonicalName: "LiteralCollector",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveSkyChannel::SkyChannel::Extract::Helper::Helper::Struct",

		CanonicalName: "HelperHelper",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveSkyChannel::SkyChannel::Extract::Helper::Helpers::HelperCollector",

		CanonicalName: "HelperCollector",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveSkyChannel::SkyChannel::Extract::Listen::TypeScriptCollector::Struct",

		CanonicalName: "ListenTypeScriptCollector",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveSkyChannel::SkyChannel::Extract::Listen::TypeScriptExtractor::Struct",

		CanonicalName: "ListenTypeScriptExtractor",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveSkyChannel::SkyChannel::Project::Channel::Struct",

		CanonicalName: "ProjectChannelRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Channel_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveSkyChannel::SkyChannel::Project::Emit::Struct",

		CanonicalName: "ProjectEmit",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Emanation_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveSkyChannel::SkyChannel::Project::Listen::Struct",

		CanonicalName: "ProjectListen",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveSkyChannel::SkyChannel::RequestCollector::Struct::Struct",

		CanonicalName: "SkyChannelRequestCollector",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveTrack::Track::Project::Domain::Struct",

		CanonicalName: "ProjectDomain",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Domain_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveTrack::Track::Project::Predicate::Enum",

		CanonicalName: "ProjectPredicateEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveTrack::Track::Project::Selection::Struct",

		CanonicalName: "ProjectSelection",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveTransport::Transport::Extract::Record::Handler::Struct",

		CanonicalName: "RecordHandlerRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveTransport::Transport::Extract::Record::Protocol::Struct",

		CanonicalName: "RecordProtocol",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveTransport::Transport::Extract::Record::RouteRow::Struct",

		CanonicalName: "RecordRouteRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveTransport::Transport::Extract::Record::RPCRow::Struct",

		CanonicalName: "RecordRPCRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveTransport::Transport::Project::Classified::Struct",

		CanonicalName: "ProjectClassified",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveTransport::Transport::Project::Classified::ClassifiedKind",

		CanonicalName: "ClassifiedKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveTransport::Transport::Project::Classified::Row",

		CanonicalName: "Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveTransport::Transport::Project::Model::Struct",

		CanonicalName: "ProjectModelRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveTransport::Transport::Project::SurfaceGraph::EdgeFields",

		CanonicalName: "EdgeFields",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Graph",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveTransport::Transport::Project::SurfaceGraph::EdgeKind",

		CanonicalName: "EdgeKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveTransport::Transport::Project::SurfaceGraph::EdgeRow",

		CanonicalName: "EdgeRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Facts::Check::Report",

		CanonicalName: "Report",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Facts::Ensure::Outcome",

		CanonicalName: "Outcome",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Facts::Ensure::Maintain_Runner",

		CanonicalName: "Maintain_Runner",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Facts::Prelude::Prelude",

		CanonicalName: "Prelude",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Facts::Proactor::Report",

		CanonicalName: "Report",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Facts::Proactor::Policy",

		CanonicalName: "Policy",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Facts::Proactor::Options",

		CanonicalName: "Options",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Facts::Proactor::Counters",

		CanonicalName: "Counters",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Facts::Proactor::Record_Kind",

		CanonicalName: "Record_Kind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Facts::Proactor::Record",

		CanonicalName: "Record",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Facts::Proactor::Event",

		CanonicalName: "Event",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Facts::Proactor::Snapshot",

		CanonicalName: "Snapshot",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Facts::Proactor::Command",

		CanonicalName: "Command",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Facts::Proactor::Flight",

		CanonicalName: "Flight",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Facts::Proactor::Flight_Key",

		CanonicalName: "Flight_Key",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Facts::Proactor::Actor_Slot",

		CanonicalName: "Actor_Slot",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Facts::Proactor::Cancel_Guard",

		CanonicalName: "Cancel_Guard",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Facts::Proactor::Forward",

		CanonicalName: "Forward",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Facts::Proactor::Session",

		CanonicalName: "Session",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Facts::Proactor::Handle",

		CanonicalName: "Handle",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Facts::Proactor::Handle_Inner",

		CanonicalName: "Handle_Inner",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Facts::Read_Only::Guard",

		CanonicalName: "Guard",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "FeatureCore::Model::Strategy",

		CanonicalName: "Strategy",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "FeatureCore::Model::TierGate",

		CanonicalName: "TierGate",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "FeatureCore::Model::Policy",

		CanonicalName: "Policy",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "FeatureCore::Model::FeatureRow",

		CanonicalName: "FeatureRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "FeatureCore::Model::CapabilityRow",

		CanonicalName: "CapabilityRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "FeatureCore::Model::FeatureDef",

		CanonicalName: "FeatureDef",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "FeatureCore::Model::CapabilityDef",

		CanonicalName: "CapabilityDef",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "FeatureCore::Model::SnapshotFeature",

		CanonicalName: "SnapshotFeature",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "FeatureCore::Model::ConformanceHook",

		CanonicalName: "ConformanceHook",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "FeatureCore::Model::FeatureSnapshot",

		CanonicalName: "FeatureSnapshot",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "FeatureCore::Model::InvariantRow",

		CanonicalName: "InvariantRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "FeatureCore::Model::GapRow",

		CanonicalName: "GapRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "FeatureCore::Model::CountsRow",

		CanonicalName: "CountsRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "FeatureCore::Model::Core",

		CanonicalName: "Core",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "FeatureCore::Registry::TierFeatureRow",

		CanonicalName: "TierFeatureRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "FeatureMatrix::Cargo::Manifest",

		CanonicalName: "Manifest",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "FeatureMatrix::Facts::Knowledge",

		CanonicalName: "Knowledge",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Cognitive",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Fixture::Environment::Cosmetic::Command_Collector::Struct",

		CanonicalName: "CosmeticCommand_Collector",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Fixture::Environment::Poison::Table::Poison::Struct",

		CanonicalName: "TablePoison",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Format::Kind::Enum",

		CanonicalName: "FormatKindEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Format::Model::Report::Struct",

		CanonicalName: "ModelReportRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Format::Outcome::Struct",

		CanonicalName: "FormatOutcomeRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Format::Rule::Blank::Rust::Support::Scan::Mid::Struct",

		CanonicalName: "ScanMid",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Format::Rule::Keys::Collector::Struct",

		CanonicalName: "KeysCollector",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Generator::Codegen::Engine::Emit::Skip::Decision",

		CanonicalName: "Decision",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Generator::Codegen::Engine::Emit::Skip::Ticket",

		CanonicalName: "Ticket",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Generator::Codegen::Engine::Emit::Struct::Struct",

		CanonicalName: "EngineEmit",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Emanation_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Generator::Codegen::Output::Eliminated::Stage::Contract::Struct",

		CanonicalName: "StageContract",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Generator::Facts::Check::Report",

		CanonicalName: "Report",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Generator::Facts::Ensure::Outcome",

		CanonicalName: "Outcome",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Generator::Facts::Ensure::Ensure_Guard",

		CanonicalName: "Ensure_Guard",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Generator::Facts::Read_Only::Guard",

		CanonicalName: "Guard",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Generator::Facts::Runner",

		CanonicalName: "Runner",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Generator::Facts::Direct",

		CanonicalName: "Direct",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Generator::Provenance::Digest::Session",

		CanonicalName: "Session",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Generator::Provenance::Merkle::Digest_Row",

		CanonicalName: "Digest_Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Generator::Provenance::Merkle::Node_Memo",

		CanonicalName: "Node_Memo",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Generator::Provenance::Model::Digest_Row::Struct",

		CanonicalName: "ModelDigest_RowRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Generator::Provenance::Model::Entry::Struct",

		CanonicalName: "ModelEntryRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Generator::Provenance::Model::Manifest::Struct",

		CanonicalName: "ModelManifest",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Generator::Runtime::Error::Enum",

		CanonicalName: "RuntimeErrorEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Generator::Runtime::Error::Result::Type",

		CanonicalName: "ErrorResultType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Generator::TypeCheck::Report",

		CanonicalName: "Report",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Generator::TypeCheck::Diagnostic",

		CanonicalName: "Diagnostic",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Generator::Validate::CheckRow",

		CanonicalName: "CheckRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "GeneratorRegistry::Owner",

		CanonicalName: "Owner",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "GeneratorRegistry::Ledger_Finding",

		CanonicalName: "Ledger_Finding",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "GeneratorRegistry::Section",

		CanonicalName: "Section",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "GeneratorRegistry::Ledger_Row",

		CanonicalName: "Ledger_Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "GeneratorRegistry::Generator",

		CanonicalName: "Generator",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "GeneratorRegistry::Derivation",

		CanonicalName: "Derivation",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "GeneratorRegistry::Extra_Artifact",

		CanonicalName: "Extra_Artifact",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "GeneratorRegistry::Input_Kind",

		CanonicalName: "Input_Kind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "GeneratorRegistry::Input_Declaration",

		CanonicalName: "Input_Declaration",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Declaration",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "GeneratorRegistry::CLI_Kind",

		CanonicalName: "CLI_Kind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "GeneratorRegistry::CLI_Verb",

		CanonicalName: "CLI_Verb",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grammar::Closed::ClosedDecl::Struct",

		CanonicalName: "ClosedClosedDecl",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grammar::Closed::Expand::Action",

		CanonicalName: "Action",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grammar::Closed::Expand::Form",

		CanonicalName: "Form",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grammar::Closed::FormClass::Struct",

		CanonicalName: "ClosedFormClass",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grammar::Template::TemplateDecl::Struct",

		CanonicalName: "TemplateTemplateDecl",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grammar::Tree::Contract::ModuleTreeDecl::Struct",

		CanonicalName: "ContractModuleTreeDecl",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grammar::Tree::Contract::TreeDirectory::Struct",

		CanonicalName: "ContractTreeDirectory",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Icon::Set::Mode",

		CanonicalName: "Mode",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Icon::Set::Struct",

		CanonicalName: "IconSet",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Collection_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Icon::Set::Report",

		CanonicalName: "Report",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Icon::SVG::Recipe",

		CanonicalName: "Recipe",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Icon::Variant::Enum",

		CanonicalName: "IconVariant",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Icon::Workbench::Theme",

		CanonicalName: "Theme",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Implementation::Implementation::Declared::Kind",

		CanonicalName: "Kind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Implementation::Implementation::Declared::Input",

		CanonicalName: "Input",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Implementation::Implementation::Read::JSON::Rows_Reader",

		CanonicalName: "Rows_Reader",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Implementation::Implementation::Record::Document::Ledger::Struct",

		CanonicalName: "DocumentLedger",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Storage_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Implementation::Implementation::Record::Document::ModuleTree::Struct",

		CanonicalName: "DocumentModuleTree",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Implementation::Implementation::Record::Document::Source::Struct",

		CanonicalName: "DocumentSourceRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Property_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Implementation::Implementation::Record::State::Candidate::Struct",

		CanonicalName: "StateCandidate",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Implementation::Implementation::Record::State::Completed::Struct",

		CanonicalName: "StateCompleted",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Implementation::Implementation::Record::State::Counts::Struct",

		CanonicalName: "StateCountsRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Implementation::Implementation::Record::State::Flight::Struct",

		CanonicalName: "StateFlight",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Implementation::Implementation::Record::State::Row::Struct",

		CanonicalName: "StateRowRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Implementation::Implementation::Record::State::StateRow::Struct",

		CanonicalName: "StateStateRowRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Implementation::Implementation::Record::State::Transition::Struct",

		CanonicalName: "StateTransition",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Implementation::Implementation::Record::State::Verification::Struct",

		CanonicalName: "StateVerification",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Implementation::Implementation::Record::Table::RestProxyRow::Struct",

		CanonicalName: "TableRestProxyRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Implementation::Implementation::Record::Table::RestSurfaceRow::Struct",

		CanonicalName: "TableRestSurfaceRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Intake::CLI::Root::Struct",

		CanonicalName: "CLIRootRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Intake::CLI::Verb::Enum",

		CanonicalName: "CLIVerbEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Intake::Contract::Result::Type",

		CanonicalName: "ContractResultType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Intake::Record::Client::Struct",

		CanonicalName: "RecordClient",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Intake::Record::ConsumerProjection::Struct",

		CanonicalName: "RecordConsumerProjection",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Emanation_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Intake::Record::Context::Struct",

		CanonicalName: "RecordContextRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Context_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Intake::Record::Observation::Struct",

		CanonicalName: "RecordObservation",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Intake::Record::Offer::Struct",

		CanonicalName: "RecordOffer",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Intake::Record::Reply::Enum",

		CanonicalName: "RecordReply",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Intake::Record::Request::Enum",

		CanonicalName: "RecordRequestEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Knowledge::Database::Type",

		CanonicalName: "KnowledgeDatabase",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Knowledge::Reader::Type",

		CanonicalName: "KnowledgeReader",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Knowledge::ReadOnly::Type",

		CanonicalName: "KnowledgeReadOnly",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Knowledge::Record::Artefact::Type",

		CanonicalName: "RecordArtefact",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Knowledge::Record::Clock::Type",

		CanonicalName: "RecordClock",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Knowledge::Record::Metadata::Type",

		CanonicalName: "RecordMetadata",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Knowledge::Record::Receipt::Type",

		CanonicalName: "RecordReceipt",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Knowledge::Record::Reconciliation::Type",

		CanonicalName: "RecordReconciliation",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Knowledge::Scope::Enum",

		CanonicalName: "KnowledgeScopeEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "KnowledgeCore::Dispatch::Outcome::Struct",

		CanonicalName: "DispatchOutcomeRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "KnowledgeCore::Duplicate::Group::Struct",

		CanonicalName: "DuplicateGroup",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Group_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "KnowledgeCore::Reconcile::Verdict::Enum",

		CanonicalName: "ReconcileVerdictEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "KnowledgeCore::Round::Outcome::Struct",

		CanonicalName: "RoundOutcomeRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "LanguageAssociations::Facts::ManifestLanguage",

		CanonicalName: "ManifestLanguage",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "LanguageAssociations::Facts::ManifestExtension",

		CanonicalName: "ManifestExtension",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "LanguageAssociations::Facts::ContributionFact",

		CanonicalName: "ContributionFact",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "LanguageAssociations::Facts::SupplementalLanguage",

		CanonicalName: "SupplementalLanguage",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "LanguageAssociations::Facts::SupplementalAlias",

		CanonicalName: "SupplementalAlias",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "LanguageAssociations::Facts::Supplemental",

		CanonicalName: "Supplemental",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "LanguageAssociations::Facts::InputFacts",

		CanonicalName: "InputFacts",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "LanguageAssociations::Model::InputDigest",

		CanonicalName: "InputDigest",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "LanguageAssociations::Model::ExtensionRow",

		CanonicalName: "ExtensionRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "LanguageAssociations::Model::FilenameRow",

		CanonicalName: "FilenameRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "LanguageAssociations::Model::PatternRow",

		CanonicalName: "PatternRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "LanguageAssociations::Model::AliasRow",

		CanonicalName: "AliasRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "LanguageAssociations::Model::Counts",

		CanonicalName: "Counts",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "LanguageAssociations::Model::Finding",

		CanonicalName: "Finding",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "LanguageAssociations::Model::Output",

		CanonicalName: "Output",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "MaintainDeclaration::Uses::Use_ast_grep::sealed::Brand",

		CanonicalName: "Brand",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "MaintainDeclaration::Uses::Use_ast_grep::Token",

		CanonicalName: "Token",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Manifest::Cargo::Entry::Struct",

		CanonicalName: "CargoEntryRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Manifest::Cargo::File::Struct",

		CanonicalName: "CargoFile",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Manifest::Kind::Enum",

		CanonicalName: "ManifestKindEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Manifest::Struct",

		CanonicalName: "ManifestManifest",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Manifest::NPM::Entry::Struct",

		CanonicalName: "NPMEntryRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Manifest::NPM::File::Struct",

		CanonicalName: "NPMFileRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Manual::Model::Catalog",

		CanonicalName: "Catalog",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Manual::Model::IconEntry",

		CanonicalName: "IconEntry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Manual::Model::Dimensions",

		CanonicalName: "Dimensions",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Manual::Model::Preset",

		CanonicalName: "Preset",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Manual::Model::Profile",

		CanonicalName: "Profile",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Manual::Model::Flavor",

		CanonicalName: "Flavor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Manual::Model::Shell",

		CanonicalName: "Shell",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Manual::Pages::Page",

		CanonicalName: "Page",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Manual::Pages::Kind",

		CanonicalName: "Kind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Oracle::Module::Node::Enum",

		CanonicalName: "ModuleNode",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Oracle::Module::Sheet::Struct",

		CanonicalName: "ModuleSheet",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Oracle::Origin::Git::Struct",

		CanonicalName: "OriginGit",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Oracle::Origin::Source::Trait",

		CanonicalName: "OriginSourceTrait",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Oracle::Origin::Working::Struct",

		CanonicalName: "OriginWorking",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Oracle::Record::Coverage::Enum",

		CanonicalName: "RecordCoverageEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Oracle::Record::Declaration::Struct",

		CanonicalName: "RecordDeclaration",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Declaration_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Oracle::Record::Evidence::Struct",

		CanonicalName: "RecordEvidence",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Oracle::Record::Kind::Enum",

		CanonicalName: "RecordKindEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Oracle::Record::Member::Struct",

		CanonicalName: "RecordMember",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Field_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Oracle::Record::MemberKind::Enum",

		CanonicalName: "RecordMemberKind",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Oracle::Record::Parameter::Struct",

		CanonicalName: "RecordParameter",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Field_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Oracle::Record::Report::Struct",

		CanonicalName: "RecordReportRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Oracle::Scan::Corpus::Struct",

		CanonicalName: "ScanCorpus",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Oracle::Scan::Import::Struct",

		CanonicalName: "ScanImport",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Oracle::Scan::Proxy::Struct",

		CanonicalName: "ScanProxy",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Oracle::Scan::Skip::Struct",

		CanonicalName: "ScanSkip",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "PerformanceCore::Model::Dimension",

		CanonicalName: "Dimension",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "PerformanceCore::Model::Source",

		CanonicalName: "Source",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "PerformanceCore::Model::OTLP_Point",

		CanonicalName: "OTLP_Point",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "PerformanceCore::Model::Extract",

		CanonicalName: "Extract",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "PerformanceCore::Model::Benchmark",

		CanonicalName: "Benchmark",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "PerformanceDocumentation::Kind",

		CanonicalName: "Kind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "PerformanceDocumentation::Why_Row",

		CanonicalName: "Why_Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "PerformanceDocumentation::Row",

		CanonicalName: "Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "PerformanceDocumentation::Collector",

		CanonicalName: "Collector",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Plan::Fault::Enum",

		CanonicalName: "PlanFaultEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Plan::Input::Struct",

		CanonicalName: "PlanInputRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Plan::Selection::Struct",

		CanonicalName: "PlanSelection",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Plan::Type::Struct",

		CanonicalName: "PlanPlanRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Query::Demand::Contract::Demand::Struct",

		CanonicalName: "ContractDemand",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Query::Demand::Contract::Reply::Struct",

		CanonicalName: "ContractReply",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Query::Demand::Contract::Request::Struct",

		CanonicalName: "ContractRequestRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Query::Demand::Contract::Result::Type",

		CanonicalName: "ContractResultType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Query::Demand::Evaluation::Lowered::Enum",

		CanonicalName: "EvaluationLowered",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Query::Demand::Evaluation::SourceInput::Struct",

		CanonicalName: "EvaluationSourceInput",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Query::Demand::Session::Struct",

		CanonicalName: "DemandSession",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Query::Exchange::Artifact::ConsumerRequire::Struct",

		CanonicalName: "ArtifactConsumerRequire",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Query::Exchange::Record::Reconciled::Struct",

		CanonicalName: "RecordReconciled",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Query::Input::Struct",

		CanonicalName: "QueryInputRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Receipt::Fault::Enum",

		CanonicalName: "ReceiptFaultEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Receipt::Observed::Struct",

		CanonicalName: "ReceiptObserved",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Receipt::Type::Struct",

		CanonicalName: "ReceiptReceipt",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reconcile::Delta::Struct",

		CanonicalName: "ReconcileDelta",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reconcile::Fault::Enum",

		CanonicalName: "ReconcileFaultEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Release::Struct",

		CanonicalName: "ReleaseRelease",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Release::Member::Struct",

		CanonicalName: "ReleaseMember",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Field_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Repository::Gitlink::Declare::Module::Model::Document::Struct",

		CanonicalName: "ModelDocument",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Repository::Gitlink::Declare::Module::Model::Outcome::Struct",

		CanonicalName: "ModelOutcomeRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Repository::Gitlink::Declare::Module::Model::Section::Struct",

		CanonicalName: "ModelSection",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Repository::Gitlink::Declare::Submodule::Struct",

		CanonicalName: "DeclareSubmodule",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Repository::Gitlink::Sync::Init::Counts::Struct",

		CanonicalName: "InitCountsRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Repository::Struct",

		CanonicalName: "RepositoryRepository",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Repository_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Repository::Read::Command::Verb::Enum",

		CanonicalName: "CommandVerbEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Repository::Read::State::Change::Kind::Enum",

		CanonicalName: "ChangeKindEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Repository::Read::State::Change::Struct",

		CanonicalName: "StateChange",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Repository::Read::State::Report::Struct",

		CanonicalName: "StateReportRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Repository::Upkeep::Mirror::Rebase::Model::Distance::Struct",

		CanonicalName: "ModelDistance",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Repository::Upkeep::Settings::Setting::Model::Call::Struct",

		CanonicalName: "ModelCall",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Resolve::Candidate::Struct",

		CanonicalName: "ResolveCandidate",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Resolve::Fact::Struct",

		CanonicalName: "ResolveFact",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Resolve::Fault::Enum",

		CanonicalName: "ResolveFaultEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Resolve::Resolution::Struct",

		CanonicalName: "ResolveResolution",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Resolve::Service::Struct",

		CanonicalName: "ResolveService",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "RunArgument::Struct",

		CanonicalName: "RunArgumentRunArgument",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Field_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "RunConfig::Struct",

		CanonicalName: "RunConfiguration",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "RunError::Enum",

		CanonicalName: "RunErrorRunError",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "RunError::Result::Type",

		CanonicalName: "RunErrorResultType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "RunProfileModel::Config::Struct",

		CanonicalName: "RunProfileModelConfiguration",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "RunProfileModel::Entry::Struct",

		CanonicalName: "RunProfileModelEntryRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Runtime::Runtime::Command::Output::Struct",

		CanonicalName: "CommandOutputRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Runtime::Runtime::Command::Supervise::Decision::Action",

		CanonicalName: "Action",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Runtime::Runtime::Command::Supervise::Decision::Struct",

		CanonicalName: "SuperviseDecisionRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Runtime::Runtime::Command::Supervise::Policy::Struct",

		CanonicalName: "SupervisePolicy",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Constraint_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Runtime::Runtime::Command::Supervise::Guard",

		CanonicalName: "Guard",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Runtime::Runtime::Walk::Entry::Struct",

		CanonicalName: "WalkEntryRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Runtime::Runtime::Walk::Found::Struct",

		CanonicalName: "WalkFound",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Runtime::Runtime::Walk::Shared::Struct",

		CanonicalName: "WalkShared",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Runtime::Runtime::Walk::Working::Struct",

		CanonicalName: "WalkWorking",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "RunWatcher::Handle::Struct",

		CanonicalName: "RunWatcherHandle",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Property_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "RunWatcher::Generation",

		CanonicalName: "Generation",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "RunWatcher::Attachment",

		CanonicalName: "Attachment",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "RunWatcher::Snapshot::Map",

		CanonicalName: "Map",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "RunWatcher::Stamp::Struct",

		CanonicalName: "RunWatcherStamp",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Adapter::CDP::Target",

		CanonicalName: "Target",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Adapter::CDP::Console_Entry",

		CanonicalName: "Console_Entry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Adapter::CDP::Exception_Entry",

		CanonicalName: "Exception_Entry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Adapter::CDP::Log_Entry",

		CanonicalName: "Log_Entry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Adapter::CDP::Events",

		CanonicalName: "Events",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Adapter::CDP::Evaluation",

		CanonicalName: "Evaluation",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Adapter::CDP::Stream_Type",

		CanonicalName: "Stream_Type",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Adapter::CDP::Client",

		CanonicalName: "Client",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Adapter::HTTP::Fetched",

		CanonicalName: "Fetched",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Adapter::Packaged::Request",

		CanonicalName: "Request",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Adapter::Packaged::Launched",

		CanonicalName: "Launched",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Adapter::Process::Completed",

		CanonicalName: "Completed",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Adapter::Process::Owned",

		CanonicalName: "Owned",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Adapter::REPL::Reply",

		CanonicalName: "Reply",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Adapter::REPL::Client",

		CanonicalName: "Client",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Assertion::Assertion",

		CanonicalName: "Assertion",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Statement",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Assertion::Evidence",

		CanonicalName: "Evidence",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Assertion::Outcome_Summary",

		CanonicalName: "Outcome_Summary",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Assertion::Outcome",

		CanonicalName: "Outcome",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Assertion::Selector",

		CanonicalName: "Selector",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Cache::Payload",

		CanonicalName: "Payload",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Cache::Verdict",

		CanonicalName: "Verdict",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Conformance::Invariant",

		CanonicalName: "Invariant",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Fixture::Extension::Snapshot_Guard",

		CanonicalName: "Snapshot_Guard",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Fixture::Extension::Staged",

		CanonicalName: "Staged",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Fixture::Git::Options",

		CanonicalName: "Options",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Fixture::Git::Repository",

		CanonicalName: "Repository",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Repository",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Fixture::Options",

		CanonicalName: "Options",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Fixture::Workspace",

		CanonicalName: "Workspace",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Fixture::Lease",

		CanonicalName: "Lease",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Log::Analyze::Activation",

		CanonicalName: "Activation",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Log::Analyze::Counts",

		CanonicalName: "Counts",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Log::Analyze::Whole_Counts",

		CanonicalName: "Whole_Counts",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Log::Analyze::Analysis",

		CanonicalName: "Analysis",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Log::Header::Header",

		CanonicalName: "Header",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Log::Locate::Options",

		CanonicalName: "Options",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Log::Locate::Environment",

		CanonicalName: "Environment",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Environment",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Log::Locate::Cocoon_Candidate",

		CanonicalName: "Cocoon_Candidate",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Log::Locate::Cocoon_Init",

		CanonicalName: "Cocoon_Init",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Log::Locate::Pointer",

		CanonicalName: "Pointer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Log::Locate::Header_Value",

		CanonicalName: "Header_Value",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Log::Locate::Log_Entry",

		CanonicalName: "Log_Entry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Log::Locate::Located",

		CanonicalName: "Located",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Log::Segment::Start",

		CanonicalName: "Start",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Log::Segment::Activation_Event",

		CanonicalName: "Activation_Event",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Log::Segment::Failed_Activation",

		CanonicalName: "Failed_Activation",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Log::Segment::Provider_Failure",

		CanonicalName: "Provider_Failure",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Log::Segment::Duplicate_Registration",

		CanonicalName: "Duplicate_Registration",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Log::Segment::Proposal_Violation",

		CanonicalName: "Proposal_Violation",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Log::Segment::Error_Line",

		CanonicalName: "Error_Line",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Log::Segment::Segment",

		CanonicalName: "Segment",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Log::Slice::Slice",

		CanonicalName: "Slice",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Log::Summary",

		CanonicalName: "Summary",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Model::Status",

		CanonicalName: "Status",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Model::Action",

		CanonicalName: "Action",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Model::Step",

		CanonicalName: "Step",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Model::Definition",

		CanonicalName: "Definition",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::ProductionParity::Binding::Request",

		CanonicalName: "Request",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::ProductionParity::Binding::Gate",

		CanonicalName: "Gate",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::ProductionParity::Environment::Profile",

		CanonicalName: "Profile",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::ProductionParity::Environment::Ports",

		CanonicalName: "Ports",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Environment",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::ProductionParity::Environment::Gate",

		CanonicalName: "Gate",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::ProductionParity::Options",

		CanonicalName: "Options",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Report::Markdown::Entry",

		CanonicalName: "Entry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Report::Markdown::Document",

		CanonicalName: "Document",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Report::Summary",

		CanonicalName: "Summary",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Report::Verdict",

		CanonicalName: "Verdict",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Report::Step_Result",

		CanonicalName: "Step_Result",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Report::Scenario_Reference",

		CanonicalName: "Scenario_Reference",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Relation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Report::Report",

		CanonicalName: "Report",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Runner::Outcome",

		CanonicalName: "Outcome",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Runner::Context",

		CanonicalName: "Context",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Context",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Runner::State",

		CanonicalName: "State",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Runner::Run_Result",

		CanonicalName: "Run_Result",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Serve::MapPath::Base",

		CanonicalName: "Base",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Serve::MapPath::Candidate",

		CanonicalName: "Candidate",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Serve::ParseArgument::Options",

		CanonicalName: "Options",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Serve::Request::Request",

		CanonicalName: "Request",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::Analysis::Struct",

		CanonicalName: "ServiceGraphAnalysis",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::Bag::Struct",

		CanonicalName: "ServiceGraphBag",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::BuildTauriStateGraph::FieldInfo",

		CanonicalName: "FieldInfo",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Graph",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::BuildTauriStateGraph::Parsed_Source",

		CanonicalName: "Parsed_Source",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::BuildTauriStateGraph::FieldCollector",

		CanonicalName: "FieldCollector",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::BuildTauriStateGraph::TauriAnalysis",

		CanonicalName: "TauriAnalysis",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Graph",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::BuildTauriStateGraph::LetFinder",

		CanonicalName: "LetFinder",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::Derive::Input",

		CanonicalName: "Input",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::DisabledImpactEntry::Struct",

		CanonicalName: "ServiceGraphDisabledImpactEntry",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::Graph::Struct",

		CanonicalName: "ServiceGraphGraphRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Graph_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::Model::Resolution",

		CanonicalName: "Resolution",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::Model::Service",

		CanonicalName: "Service",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::Model::Consumer",

		CanonicalName: "Consumer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::Model::ImportBinding",

		CanonicalName: "ImportBinding",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Link",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::Model::Call",

		CanonicalName: "Call",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::Model::CollectionCall",

		CanonicalName: "CollectionCall",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::Model::Registration",

		CanonicalName: "Registration",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::Model::Unresolved",

		CanonicalName: "Unresolved",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::Model::Dynamic",

		CanonicalName: "Dynamic",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::Model::UnusedRegistration",

		CanonicalName: "UnusedRegistration",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::Model::UnusedService",

		CanonicalName: "UnusedService",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::Model::DynamicOnlyService",

		CanonicalName: "DynamicOnlyService",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::Model::DuplicateModule",

		CanonicalName: "DuplicateModule",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Namespace",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::Model::Duplicate",

		CanonicalName: "Duplicate",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::Model::MultiRegistrant",

		CanonicalName: "MultiRegistrant",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::Model::Exposed",

		CanonicalName: "Exposed",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::Model::TauriProvider",

		CanonicalName: "TauriProvider",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::Model::MissingProvider",

		CanonicalName: "MissingProvider",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::Model::Finding",

		CanonicalName: "Finding",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::Options::Struct",

		CanonicalName: "ServiceGraphOptionsRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::ParseAccessorBagKeys::Collector",

		CanonicalName: "Collector",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::ParseAccessorResolves::Collector",

		CanonicalName: "Collector",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::ParseFile::Parsed",

		CanonicalName: "Parsed",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::ParseFile::Collector",

		CanonicalName: "Collector",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::ParseManageCalls::Collector",

		CanonicalName: "Collector",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::ParseRustAliases::Collector",

		CanonicalName: "Collector",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::ParseRustTypeNames::Collector",

		CanonicalName: "Collector",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::ParseStateConsumers::Collector",

		CanonicalName: "Collector",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::Profile::Struct",

		CanonicalName: "ServiceGraphProfile",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::ProfileResult::PruneCandidate",

		CanonicalName: "PruneCandidate",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::ProfileResult::Struct",

		CanonicalName: "ServiceGraphProfileResult",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::ReadBagReaders::Collector",

		CanonicalName: "Collector",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::Resolver::Struct",

		CanonicalName: "ServiceGraphResolver",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::Result::Struct",

		CanonicalName: "ServiceGraphResultRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::RustSource::Struct",

		CanonicalName: "ServiceGraphRustSource",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Property_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::Summary::FactsSummary",

		CanonicalName: "FactsSummary",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::Summary::WorkbenchSummary",

		CanonicalName: "WorkbenchSummary",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::Summary::BagSummary",

		CanonicalName: "BagSummary",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::Summary::TauriSummary",

		CanonicalName: "TauriSummary",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::Summary::Struct",

		CanonicalName: "ServiceGraphSummaryRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::Tauri::Struct",

		CanonicalName: "ServiceGraphTauri",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "StateAuthority::Input",

		CanonicalName: "Input",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "StateAuthority::ServiceUpstream",

		CanonicalName: "ServiceUpstream",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "StateAuthority::ServiceFact",

		CanonicalName: "ServiceFact",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "StateAuthority::GateFact",

		CanonicalName: "GateFact",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "StateAuthority::Projection",

		CanonicalName: "Projection",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "StateAuthority::CocoonOwnership",

		CanonicalName: "CocoonOwnership",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "StateAuthority::Mirror",

		CanonicalName: "Mirror",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "StateAuthority::DomMirror",

		CanonicalName: "DomMirror",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "StateAuthority::AdapterPolicyFile",

		CanonicalName: "AdapterPolicyFile",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "StateAuthority::AdapterFamilyPolicy",

		CanonicalName: "AdapterFamilyPolicy",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "StateAuthority::AdapterChannelPolicy",

		CanonicalName: "AdapterChannelPolicy",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "StateAuthority::AdapterPolicy",

		CanonicalName: "AdapterPolicy",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "StateAuthority::RemovedSymbol",

		CanonicalName: "RemovedSymbol",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "StateAuthority::InstallSite",

		CanonicalName: "InstallSite",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "StateAuthority::DomainRow",

		CanonicalName: "DomainRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "StateAuthority::DerivedFrom",

		CanonicalName: "DerivedFrom",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "StateAuthority::Summary",

		CanonicalName: "Summary",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "StateAuthority::Output",

		CanonicalName: "Output",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "StateAuthority::Domain",

		CanonicalName: "Domain",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Domain",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "TelemetryStack::Verb::Enum",

		CanonicalName: "TelemetryStackVerbEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "TemplateCore::Model::Struct",

		CanonicalName: "TemplateCoreModelRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "TemplateCore::TsconfigCheck::Model::Struct",

		CanonicalName: "TsconfigCheckModelRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Test::CertificateSchema::Leaf",

		CanonicalName: "Leaf",

		NewPath: None,

		Classification: "Test_Reviewed_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Test::CertificateSchema::Upper",

		CanonicalName: "Upper",

		NewPath: None,

		Classification: "Test_Reviewed_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Test::DispatchRoutes::Support::Collector::Struct",

		CanonicalName: "SupportCollectorRow",

		NewPath: None,

		Classification: "Test_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Test::DispatchRoutes::Support::Extracted::Struct",

		CanonicalName: "SupportExtracted",

		NewPath: None,

		Classification: "Test_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Test::Export::Support::Environment::Struct",

		CanonicalName: "SupportEnvironment",

		NewPath: None,

		Classification: "Test_RenamePropagate_Environment_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Test::GenerationEffect::Support::Echo::Struct",

		CanonicalName: "SupportEchoRow",

		NewPath: None,

		Classification: "Test_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Test::GenerationEffect::Support::Scratch::Struct",

		CanonicalName: "SupportScratch",

		NewPath: None,

		Classification: "Test_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Test::Identity::Contract::Support::Case::Struct",

		CanonicalName: "SupportCaseRow",

		NewPath: None,

		Classification: "Test_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Test::Identity::Contract::Support::Contract::Struct",

		CanonicalName: "SupportContractRow",

		NewPath: None,

		Classification: "Test_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Test::Identity::Contract::Support::Key::Struct",

		CanonicalName: "SupportKeyRow",

		NewPath: None,

		Classification: "Test_RenamePropagate_Property_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Test::Identity::Contract::Support::Recorded::Struct",

		CanonicalName: "SupportRecorded",

		NewPath: None,

		Classification: "Test_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Test::Identity::Contract::Support::Text::Struct",

		CanonicalName: "SupportTextRow",

		NewPath: None,

		Classification: "Test_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Test::Identity::Contract::Support::Vector::Struct",

		CanonicalName: "SupportVectorRow",

		NewPath: None,

		Classification: "Test_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Test::Identity::Derivation::Support::Case::Struct",

		CanonicalName: "SupportCaseRowType",

		NewPath: None,

		Classification: "Test_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Test::Identity::Derivation::Support::Vector::Struct",

		CanonicalName: "SupportVectorRowType",

		NewPath: None,

		Classification: "Test_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Test::Static::Support::Fixture::Struct",

		CanonicalName: "SupportFixtureRow",

		NewPath: None,

		Classification: "Test_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Test::TypeScript::Support::Echo::Struct",

		CanonicalName: "SupportEchoRowType",

		NewPath: None,

		Classification: "Test_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Test::TypeScriptValidation::Support::Checked::Struct",

		CanonicalName: "SupportChecked",

		NewPath: None,

		Classification: "Test_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Test::Validate::LocalStyle",

		CanonicalName: "LocalStyle",

		NewPath: None,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ToolsCore::CoverageMatrix::GapRegister::GapRow",

		CanonicalName: "GapRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ToolsCore::CoverageMatrix::GapRegister::Row",

		CanonicalName: "Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ToolsCore::CoverageMatrix::TableRow",

		CanonicalName: "TableRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ToolsCore::CoverageMatrix::Table",

		CanonicalName: "Table",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ToolsCore::CoverageMatrix::GroupRow",

		CanonicalName: "GroupRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ToolsCore::CoverageMatrix::Group",

		CanonicalName: "Group",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Group",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ToolsCore::CoverageMatrix::GroupCounts",

		CanonicalName: "GroupCounts",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ToolsCore::CoverageMatrix::Evaluation",

		CanonicalName: "Evaluation",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ToolsCore::NLS::Projection::PackageRow",

		CanonicalName: "PackageRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ToolsCore::NLS::Projection::LocaleRow",

		CanonicalName: "LocaleRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ToolsCore::NLS::Projection::LabelRow",

		CanonicalName: "LabelRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ToolsCore::NLS::Projection::OutputFile",

		CanonicalName: "OutputFile",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ToolsCore::NLS::Projection::Output",

		CanonicalName: "Output",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ToolsCore::NLS::Projection::Locale_Visitor",

		CanonicalName: "Locale_Visitor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ToolsCore::PruneIncremental::Scope",

		CanonicalName: "Scope",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Scope",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ToolsCore::PruneIncremental::Options",

		CanonicalName: "Options",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ToolsCore::PruneIncremental::Candidate",

		CanonicalName: "Candidate",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ToolsCore::PruneIncremental::SectionReport",

		CanonicalName: "SectionReport",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ToolsCore::PruneIncremental::Report",

		CanonicalName: "Report",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ToolsCore::PruneIncremental::Build_Gc_Mode",

		CanonicalName: "Build_Gc_Mode",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ToolsCore::PruneIncremental::Session",

		CanonicalName: "Session",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ToolsCore::TauriConfig::Configs",

		CanonicalName: "Configs",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Transfer::File::Struct",

		CanonicalName: "TransferFile",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Transfer::Struct",

		CanonicalName: "TransferTransfer",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ValidateModel::Options::Struct",

		CanonicalName: "ValidateModelOptionsRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ValidateModel::Parse::Define_Row",

		CanonicalName: "Define_Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ValidateModel::Parse::Descriptor",

		CanonicalName: "Descriptor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ValidateModel::Parse::Generate_Entry",

		CanonicalName: "Generate_Entry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ValidateModel::Parse::Generate_Handler",

		CanonicalName: "Generate_Handler",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ValidateModel::Parse::Environment_Kind",

		CanonicalName: "Environment_Kind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ValidateModel::Parse::Environment_Access",

		CanonicalName: "Environment_Access",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ValidateModel::Parse::Runtime_Ts_Hit",

		CanonicalName: "Runtime_Ts_Hit",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ValidateModel::Parse::Tier_Pick",

		CanonicalName: "Tier_Pick",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ValidateModel::Parse::Resolve_Flags",

		CanonicalName: "Resolve_Flags",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ValidateModel::Parse::Sky_Define_Flags",

		CanonicalName: "Sky_Define_Flags",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ValidateModel::Parse::Sky_Baked_Flags",

		CanonicalName: "Sky_Baked_Flags",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ValidateModel::Parse::Handler_Visitor",

		CanonicalName: "Handler_Visitor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ValidateModel::Parse::Language_Arms_Visitor",

		CanonicalName: "Language_Arms_Visitor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ValidateModel::Parse::Define_Table_Visitor",

		CanonicalName: "Define_Table_Visitor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ValidateModel::Parse::Environment_Visitor",

		CanonicalName: "Environment_Visitor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ValidateModel::Parse::Process_Environment_Visitor",

		CanonicalName: "Process_Environment_Visitor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ValidateModel::Parse::Land_Tiers_Visitor",

		CanonicalName: "Land_Tiers_Visitor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ValidateModel::Parse::Runtime_Ts_Visitor",

		CanonicalName: "Runtime_Ts_Visitor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ValidateModel::Parse::Tier_Unions_Visitor",

		CanonicalName: "Tier_Unions_Visitor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ValidateModel::Parse::Tier_Defaults_Visitor",

		CanonicalName: "Tier_Defaults_Visitor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ValidateModel::Parse::Channel_Route_Visitor",

		CanonicalName: "Channel_Route_Visitor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ValidateModel::Parse::Resolve_Visitor",

		CanonicalName: "Resolve_Visitor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ValidateModel::Parse::Define_Block_Visitor",

		CanonicalName: "Define_Block_Visitor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ValidateModel::Parse::Define_Block_Finder",

		CanonicalName: "Define_Block_Finder",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ValidateModel::Parse::Shim_Fallback_Visitor",

		CanonicalName: "Shim_Fallback_Visitor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ValidateModel::Parse::Baked_Visitor",

		CanonicalName: "Baked_Visitor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ValidateModel::Parse::Runtime_Rust_Hit",

		CanonicalName: "Runtime_Rust_Hit",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ValidateModel::Parse::Runtime_Rust_Visitor",

		CanonicalName: "Runtime_Rust_Visitor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ValidateModel::Parse::Local_Binding_Visitor",

		CanonicalName: "Local_Binding_Visitor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ValidateModel::Parse::Tauri_Plugin_Visitor",

		CanonicalName: "Tauri_Plugin_Visitor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ValidateModel::Report::Level",

		CanonicalName: "Level",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ValidateModel::Report::Result",

		CanonicalName: "Result",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ValidateModel::Report::Counts",

		CanonicalName: "Counts",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ValidateModel::Report::Report",

		CanonicalName: "Report",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ValidateModel::Repository::Walk_Options",

		CanonicalName: "Walk_Options",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Repository",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ValidateModel::Repository::Diff",

		CanonicalName: "Diff",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "VerificationMatrix::Model::Invariant_Kind",

		CanonicalName: "Invariant_Kind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "VerificationMatrix::Model::Gate_Kind",

		CanonicalName: "Gate_Kind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "VerificationMatrix::Model::Gate_Reference",

		CanonicalName: "Gate_Reference",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Relation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "VerificationMatrix::Model::Gate_Input",

		CanonicalName: "Gate_Input",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "VerificationMatrix::Model::Test_Reference",

		CanonicalName: "Test_Reference",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Relation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "VerificationMatrix::Model::Control_Kind",

		CanonicalName: "Control_Kind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "VerificationMatrix::Model::Negative_Control",

		CanonicalName: "Negative_Control",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "VerificationMatrix::Model::Evidence_Reference",

		CanonicalName: "Evidence_Reference",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Relation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "VerificationMatrix::Model::Probe_Reference",

		CanonicalName: "Probe_Reference",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Relation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "VerificationMatrix::Model::Row",

		CanonicalName: "Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "VerificationMatrix::Model::Coverage",

		CanonicalName: "Coverage",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "VerificationMatrix::Model::Finding_Kind",

		CanonicalName: "Finding_Kind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "VerificationMatrix::Model::Finding",

		CanonicalName: "Finding",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "VerificationMatrix::Model::Gap",

		CanonicalName: "Gap",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Placeholder",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "VerificationMatrix::Model::Matrix",

		CanonicalName: "Matrix",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Verify::Fault::Enum",

		CanonicalName: "VerifyFaultEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Verify::Replay::Divergence::Struct",

		CanonicalName: "ReplayDivergence",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Verify::Replay::Report::Struct",

		CanonicalName: "ReplayReportRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "WorkspaceTopology::Domain::Domain",

		CanonicalName: "Domain",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Domain",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "WorkspaceTopology::Domain::Input",

		CanonicalName: "Input",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "WorkspaceTopology::Model::Package",

		CanonicalName: "Package",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Group",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "WorkspaceTopology::Model::Export_Rule",

		CanonicalName: "Export_Rule",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "WorkspaceTopology::Model::Package_Dependency",

		CanonicalName: "Package_Dependency",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "WorkspaceTopology::Model::External_Pin",

		CanonicalName: "External_Pin",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "WorkspaceTopology::Model::Tsconfig_Path",

		CanonicalName: "Tsconfig_Path",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "WorkspaceTopology::Model::Source_Alias",

		CanonicalName: "Source_Alias",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "WorkspaceTopology::Model::Crate",

		CanonicalName: "Crate",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "WorkspaceTopology::Model::Workspace_Dependency",

		CanonicalName: "Workspace_Dependency",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "WorkspaceTopology::Model::Crate_Edge",

		CanonicalName: "Crate_Edge",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Link",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "WorkspaceTopology::Model::Finding",

		CanonicalName: "Finding",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "WorkspaceTopology::Model::Map",

		CanonicalName: "Map",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "WorkspaceTopology::Owner::Package_Spec",

		CanonicalName: "Package_Spec",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "WorkspaceTopology::Owner::Export_Spec",

		CanonicalName: "Export_Spec",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "WorkspaceTopology::Owner::Dependency_Spec",

		CanonicalName: "Dependency_Spec",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "WorkspaceTopology::Owner::Pin_Spec",

		CanonicalName: "Pin_Spec",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "WorkspaceTopology::Owner::Tsconfig_Spec",

		CanonicalName: "Tsconfig_Spec",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "WorkspaceTopology::Owner::Alias_Block_Spec",

		CanonicalName: "Alias_Block_Spec",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Dependency::Crate_Pin::Section",

		CanonicalName: "Section",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Dependency::Crate_Pin::Struct",

		CanonicalName: "CratePin",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &["Section"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Dependency::Drift::Severity",

		CanonicalName: "Severity",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Dependency::Drift::Finding",

		CanonicalName: "Finding",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &["Severity"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Dependency::Drift::Summary",

		CanonicalName: "Summary",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &["Finding"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Dependency::Extension::Struct",

		CanonicalName: "DependencyExtension",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Dependency::Gitlink::Struct",

		CanonicalName: "DependencyGitlink",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Dependency::Manifest::Struct",

		CanonicalName: "DependencyManifest",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[
			"CratePin",
			"DependencyExtension",
			"DependencyGitlink",
			"DependencyPackageManager",
			"DependencyUpstream",
		],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Dependency::Package_Manager::Override",

		CanonicalName: "Override",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Dependency::Package_Manager::Package_Extension",

		CanonicalName: "Package_Extension",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Dependency::Package_Manager::Struct",

		CanonicalName: "DependencyPackageManager",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &["Override", "Package_Extension"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Dependency::Project::Cargo",

		CanonicalName: "Cargo",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Dependency::Project::Package",

		CanonicalName: "Package",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Dependency::Project::Pnpm_Override",

		CanonicalName: "Pnpm_Override",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Dependency::Project::Pnpm_Extension",

		CanonicalName: "Pnpm_Extension",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Dependency::Project::Pnpm",

		CanonicalName: "Pnpm",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Dependency::Project::Product_Extension",

		CanonicalName: "Product_Extension",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Dependency::Project::Product",

		CanonicalName: "Product",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Dependency::Project::Gitlink",

		CanonicalName: "Gitlink",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Dependency::Project::Gitlinks",

		CanonicalName: "Gitlinks",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Collection",

		Dependencies: &["Gitlink"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Dependency::Project::Upstream",

		CanonicalName: "Upstream",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Dependency::Project::Struct",

		CanonicalName: "DependencyProject",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[
			"Cargo", "Package", "Pnpm", "Product", "Gitlinks", "Upstream",
		],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Dependency::Provenance::Target",

		CanonicalName: "Target",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Dependency::Provenance::Struct",

		CanonicalName: "DependencyProvenance",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &["Target", "DependencyManifest"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Dependency::Toolchain::Row",

		CanonicalName: "Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Dependency::Upstream::Struct",

		CanonicalName: "DependencyUpstream",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DocumentationCore::Scope::Struct",

		CanonicalName: "DocumentationScope",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DocumentationCore::Verb::Enum",

		CanonicalName: "DocumentationVerb",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "BuildTarget::Supported::Row",

		CanonicalName: "Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Pipeline::StageDescriptor",

		CanonicalName: "StageDescriptor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Pipeline::StageRow",

		CanonicalName: "StageRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &["StageDescriptor", "BuildStageKind"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Build::Pipeline::BuildStageKind",

		CanonicalName: "BuildStageKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["StageRow", "Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "AssetTables::Model::InputDigestContainer",

		CanonicalName: "InputDigestContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "AssetTables::Model::MIMERowContainer",

		CanonicalName: "MIMERowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "AssetTables::Model::ThemeRowContainer",

		CanonicalName: "ThemeRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "AssetTables::Model::IconRowContainer",

		CanonicalName: "IconRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "AssetTables::Model::AssetRowContainer",

		CanonicalName: "AssetRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "AssetTables::Model::GalleryRowContainer",

		CanonicalName: "GalleryRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "AssetTables::Model::CountsContainer",

		CanonicalName: "CountsContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "AssetTables::Model::FindingContainer",

		CanonicalName: "FindingContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "AssetTables::Model::OutputContainer",

		CanonicalName: "OutputContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Boundary::Elements::ElementSummary::ElementSummaryContainer",

		CanonicalName: "ElementSummaryContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Boundary::Report::Summary::ReportSummaryContainer",

		CanonicalName: "ReportSummaryContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenDirectoryFence::DirectoryFence::Target::Struct",

		CanonicalName: "Struct",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenTransport::Output::Transport::Rust::RenderRust::EntryRow",

		CanonicalName: "EntryRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenTransport::Output::Transport::Rust::RenderRust::ChannelRow",

		CanonicalName: "ChannelRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Derivation::SelfSolution::Input",

		CanonicalName: "Input",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Derivation::SelfSolution::Output",

		CanonicalName: "Output",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Derivation::SelfSolution::Domain",

		CanonicalName: "Domain",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Functionality::Claims::ClaimFields",

		CanonicalName: "ClaimFields",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Functionality::Claims::Claim",

		CanonicalName: "Claim",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Gate::Outcome::GateOutcome",

		CanonicalName: "GateOutcome",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Registry::Ledger::Artifact::ArtifactRow",

		CanonicalName: "ArtifactRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Registry::Ledger::Finding::FindingRow",

		CanonicalName: "FindingRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Registry::Ledger::Owner::OwnerRow",

		CanonicalName: "OwnerRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Registry::Ledger::Row::GeneratorRow",

		CanonicalName: "GeneratorRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Template::EnvironmentLayerDescriptor::Model::Chunk",

		CanonicalName: "Chunk",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Template::EnvironmentLayerDescriptor::Model::Sample",

		CanonicalName: "Sample",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Template::EnvironmentLayerDescriptor::Model::Layer",

		CanonicalName: "Layer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Template::EnvironmentLayerDescriptor::Model::Inventory_Layer",

		CanonicalName: "Inventory_Layer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Check::Container_Measurement::CounterRow",

		CanonicalName: "CounterRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Check::Container_Placeholder::LinkTargetRow",

		CanonicalName: "LinkTargetRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Check::Dependency_Graph::Dependency",

		CanonicalName: "Dependency",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Check::Dependency_Graph::Member",

		CanonicalName: "Member",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Check::Dependency_Graph::Module_Declaration",

		CanonicalName: "Module_Declaration",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Check::Dependency_Graph::Resolved_Module_Declaration",

		CanonicalName: "Resolved_Module_Declaration",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Check::Dependency_Graph::Include_Declaration",

		CanonicalName: "Include_Declaration",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Check::Dependency_Graph::Findings",

		CanonicalName: "Findings",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ContributionGraph::Model::ProfileLivenessContainer",

		CanonicalName: "ProfileLivenessContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ContributionGraph::Model::GraphFindingContainer",

		CanonicalName: "GraphFindingContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ContributionGraph::Model::GateDefinitionContainer",

		CanonicalName: "GateDefinitionContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ContributionGraph::Model::InputDigestContainer",

		CanonicalName: "InputDigestContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ContributionGraph::Model::OrphanContainer",

		CanonicalName: "OrphanContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ContributionGraph::Model::PruneCandidateContainer",

		CanonicalName: "PruneCandidateContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ContributionGraph::Model::EdgeContainer",

		CanonicalName: "EdgeContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ContributionGraph::Model::CommandNodeContainer",

		CanonicalName: "CommandNodeContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ContributionGraph::Model::MenuNodeContainer",

		CanonicalName: "MenuNodeContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ContributionGraph::Model::KeybindingNodeContainer",

		CanonicalName: "KeybindingNodeContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ContributionGraph::Model::ExtensionPointNodeContainer",

		CanonicalName: "ExtensionPointNodeContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ContributionGraph::Model::ConfigurationNodeContainer",

		CanonicalName: "ConfigurationNodeContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ContributionGraph::Model::ViewNodeContainer",

		CanonicalName: "ViewNodeContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ContributionGraph::Model::ViewContainerNodeContainer",

		CanonicalName: "ViewContainerNodeContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ContributionGraph::Model::ContextKeyNodeContainer",

		CanonicalName: "ContextKeyNodeContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ContributionGraph::Model::APIProposalNodeContainer",

		CanonicalName: "APIProposalNodeContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ContributionGraph::Model::ActivationEventNodeContainer",

		CanonicalName: "ActivationEventNodeContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ContributionGraph::Model::ExtensionDependencyNodeContainer",

		CanonicalName: "ExtensionDependencyNodeContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ContributionGraph::Model::LanguageNodeContainer",

		CanonicalName: "LanguageNodeContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ContributionGraph::Model::GrammarNodeContainer",

		CanonicalName: "GrammarNodeContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ContributionGraph::Model::ThemeNodeContainer",

		CanonicalName: "ThemeNodeContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ContributionGraph::Model::ExtensionNodeContainer",

		CanonicalName: "ExtensionNodeContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ContributionGraph::Model::ModuleNodeContainer",

		CanonicalName: "ModuleNodeContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ContributionGraph::Model::CountsContainer",

		CanonicalName: "CountsContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ContributionGraph::Model::GraphContainer",

		CanonicalName: "GraphContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DecisionPolicy::Model::DecisionContainer",

		CanonicalName: "DecisionContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DecisionPolicy::Model::SummaryContainer",

		CanonicalName: "SummaryContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DecisionPolicy::Model::FindingContainer",

		CanonicalName: "FindingContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DecisionPolicy::Model::OutputContainer",

		CanonicalName: "OutputContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Relay::MainContext::Struct",

		CanonicalName: "Struct",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Relay::Routes::Literals::Struct",

		CanonicalName: "Struct",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveSkyChannel::SkyChannel::Extract::Emit::Target::Enum",

		CanonicalName: "Enum",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveTransport::Transport::Project::Classified::SourceFields",

		CanonicalName: "SourceFields",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveTransport::Transport::Project::Classified::SourceKind",

		CanonicalName: "SourceKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveTransport::Transport::Project::Classified::Source",

		CanonicalName: "Source",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "FeatureMatrix::Cargo::ManifestContainer",

		CanonicalName: "ManifestContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "FeatureMatrix::Facts::KnowledgeContainer",

		CanonicalName: "KnowledgeContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Format::Exclusion::Model::Group",

		CanonicalName: "Group",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Format::Exclusion::Model::Rule",

		CanonicalName: "Rule",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Format::Target::Struct",

		CanonicalName: "Struct",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Generator::Projection::Pool",

		CanonicalName: "Pool",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "GeneratorRegistry::OwnerRow",

		CanonicalName: "OwnerRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "GeneratorRegistry::FindingRow",

		CanonicalName: "FindingRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "GeneratorRegistry::LedgerRow",

		CanonicalName: "LedgerRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "GeneratorRegistry::GeneratorRow",

		CanonicalName: "GeneratorRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "GeneratorRegistry::DerivationRow",

		CanonicalName: "DerivationRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "GeneratorRegistry::ExtraArtifactRow",

		CanonicalName: "ExtraArtifactRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "GeneratorRegistry::InputDeclarationRow",

		CanonicalName: "InputDeclarationRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "GeneratorRegistry::CLIVerbRow",

		CanonicalName: "CLIVerbRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "LanguageAssociations::Model::InputDigestContainer",

		CanonicalName: "InputDigestContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "LanguageAssociations::Model::ExtensionRowContainer",

		CanonicalName: "ExtensionRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "LanguageAssociations::Model::FilenameRowContainer",

		CanonicalName: "FilenameRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "LanguageAssociations::Model::PatternRowContainer",

		CanonicalName: "PatternRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "LanguageAssociations::Model::AliasRowContainer",

		CanonicalName: "AliasRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "LanguageAssociations::Model::CountsContainer",

		CanonicalName: "CountsContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "LanguageAssociations::Model::FindingContainer",

		CanonicalName: "FindingContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "LanguageAssociations::Model::OutputContainer",

		CanonicalName: "OutputContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Plan::Selection::SelectionContainer",

		CanonicalName: "SelectionContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Plan::Type::PlanContainer",

		CanonicalName: "PlanContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Query::Demand::Evaluation::Dependency::Struct",

		CanonicalName: "Struct",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Receipt::Observed::ObservedContainer",

		CanonicalName: "ObservedContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Receipt::Type::ReceiptContainer",

		CanonicalName: "ReceiptContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Reconcile::Delta::DeltaContainer",

		CanonicalName: "DeltaContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Resolve::Candidate::CandidateContainer",

		CanonicalName: "CandidateContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Resolve::Fact::FactContainer",

		CanonicalName: "FactContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Resolve::Resolution::ResolutionContainer",

		CanonicalName: "ResolutionContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "StateAuthority::ServiceUpstreamContainer",

		CanonicalName: "ServiceUpstreamContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "StateAuthority::ServiceFactContainer",

		CanonicalName: "ServiceFactContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "StateAuthority::GateFactContainer",

		CanonicalName: "GateFactContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "StateAuthority::ProjectionContainer",

		CanonicalName: "ProjectionContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "StateAuthority::CocoonOwnershipContainer",

		CanonicalName: "CocoonOwnershipContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "StateAuthority::MirrorContainer",

		CanonicalName: "MirrorContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "StateAuthority::DomMirrorContainer",

		CanonicalName: "DomMirrorContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "StateAuthority::RemovedSymbolContainer",

		CanonicalName: "RemovedSymbolContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "StateAuthority::InstallSiteContainer",

		CanonicalName: "InstallSiteContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "StateAuthority::DomainRowContainer",

		CanonicalName: "DomainRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "StateAuthority::DerivedFromContainer",

		CanonicalName: "DerivedFromContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "StateAuthority::SummaryContainer",

		CanonicalName: "SummaryContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "StateAuthority::OutputContainer",

		CanonicalName: "OutputContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ToolsCore::PruneIncremental::OptionsContainer",

		CanonicalName: "OptionsContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ToolsCore::PruneIncremental::CandidateContainer",

		CanonicalName: "CandidateContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ToolsCore::PruneIncremental::SectionReportContainer",

		CanonicalName: "SectionReportContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ToolsCore::PruneIncremental::ReportContainer",

		CanonicalName: "ReportContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ToolsCore::TauriConfig::ConfigsContainer",

		CanonicalName: "ConfigsContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ValidateModel::Report::ResultContainer",

		CanonicalName: "ResultContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ValidateModel::Report::CountsContainer",

		CanonicalName: "CountsContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ValidateModel::Report::ReportContainer",

		CanonicalName: "ReportContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "VerificationMatrix::Model::MatrixRow",

		CanonicalName: "MatrixRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "VerificationMatrix::Model::MatrixCoverage",

		CanonicalName: "MatrixCoverage",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "VerificationMatrix::Model::MatrixFinding",

		CanonicalName: "MatrixFinding",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "VerificationMatrix::Model::MatrixGap",

		CanonicalName: "MatrixGap",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "VerificationMatrix::Model::MatrixContainer",

		CanonicalName: "MatrixContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Verify::Replay::Report::ReplayReportContainer",

		CanonicalName: "ReplayReportContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Check::Rename_Migration::RenameGateRow",

		CanonicalName: "RenameGateRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveDTO::DTO::Manifest::Allow::ManifestAllowContainer",

		CanonicalName: "ManifestAllowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveDTO::DTO::Manifest::Classification::ManifestClassificationContainer",

		CanonicalName: "ManifestClassificationContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveDTO::DTO::Manifest::Family::ManifestFamilyRowContainer",

		CanonicalName: "ManifestFamilyRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveDTO::DTO::Manifest::Family_Manifest::ManifestFamily_ManifestContainer",

		CanonicalName: "ManifestFamily_ManifestContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveDTO::DTO::Manifest::Mapped::ManifestMappedContainer",

		CanonicalName: "ManifestMappedContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveDTO::DTO::Manifest::Outputs::ManifestOutputsContainer",

		CanonicalName: "ManifestOutputsContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveDTO::DTO::Manifest::Pending::ManifestPendingContainer",

		CanonicalName: "ManifestPendingContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveDTO::DTO::Model::Family_Model::ModelFamily_ModelContainer",

		CanonicalName: "ModelFamily_ModelContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveDTO::DTO::Model::Field_Model::ModelField_ModelContainer",

		CanonicalName: "ModelField_ModelContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveDTO::DTO::Model::Item_Model::ModelItem_ModelContainer",

		CanonicalName: "ModelItem_ModelContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveDTO::DTO::Model::Mountain_Item::ModelMountain_ItemContainer",

		CanonicalName: "ModelMountain_ItemContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveDTO::DTO::Model::Project::ModelProjectContainer",

		CanonicalName: "ModelProjectContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveDTO::DTO::Model::Variant_Model::ModelVariant_ModelContainer",

		CanonicalName: "ModelVariant_ModelContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveDTO::DTO::Raw::Raw_Family::RawRaw_FamilyContainer",

		CanonicalName: "RawRaw_FamilyContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveDTO::DTO::Raw::Raw_Field::RawRaw_FieldContainer",

		CanonicalName: "RawRaw_FieldContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveDTO::DTO::Raw::Raw_Item::RawRaw_ItemContainer",

		CanonicalName: "RawRaw_ItemContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveDTO::DTO::Raw::Raw_Variant::RawRaw_VariantContainer",

		CanonicalName: "RawRaw_VariantContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveDTO::DTO::Raw::Serde_Info::RawSerde_InfoContainer",

		CanonicalName: "RawSerde_InfoContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveDTO::DTO::Raw::Wire_Pair::RawWire_PairContainer",

		CanonicalName: "RawWire_PairContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenDTO::Derivation::DTO::InputContainer",

		CanonicalName: "InputContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenDTO::Derivation::DTO::RenderedContainer",

		CanonicalName: "RenderedContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenDTO::Derivation::DTO::OutputContainer",

		CanonicalName: "OutputContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenDTO::Generator::DTO::Alias::Node::AliasNodeContainer",

		CanonicalName: "AliasNodeContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Rename::Selected",

		CanonicalName: "Selected",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Rename::Report",

		CanonicalName: "Report",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Check::Generated_Projection_Freshness::Schema_Name",

		CanonicalName: "Schema_Name",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Derive::Command::Project::Contribution::ProjectContributionContainer",

		CanonicalName: "ProjectContributionContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Derive::Command::Project::Extraction::ProjectExtractionContainer",

		CanonicalName: "ProjectExtractionContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Derive::Command::Project::Registration::ProjectRegistrationContainer",

		CanonicalName: "ProjectRegistrationContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Derive::Define::Project::Row::ProjectRowRowContainer",

		CanonicalName: "ProjectRowRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Derive::Diff::Extract::Contract::Found::ContractFoundContainer",

		CanonicalName: "ContractFoundContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Derive::Diff::Project::Realization::ProjectRealizationContainer",

		CanonicalName: "ProjectRealizationContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Derive::Diff::Project::Receipt::ProjectReceiptRowContainer",

		CanonicalName: "ProjectReceiptRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Derive::IPC::Project::Cancellation::ProjectCancellationContainer",

		CanonicalName: "ProjectCancellationContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Derive::IPC::Project::Operation::ProjectOperationRowContainer",

		CanonicalName: "ProjectOperationRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Derive::IPC::Project::Outcome::ProjectOutcomeRowContainer",

		CanonicalName: "ProjectOutcomeRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Derive::IPC::Project::Parameter::ProjectParameterContainer",

		CanonicalName: "ProjectParameterContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Derive::Registration::Extract::Found::ExtractFoundRowContainer",

		CanonicalName: "ExtractFoundRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Derive::Registration::Project::Receipt::ProjectReceiptRowTypeContainer",

		CanonicalName: "ProjectReceiptRowTypeContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Derive::Registration::Project::Service::ProjectServiceContainer",

		CanonicalName: "ProjectServiceContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Derive::Relay::Check::Report::CheckReportRowContainer",

		CanonicalName: "CheckReportRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Derive::Relay::Check::Vocabulary::CheckVocabularyContainer",

		CanonicalName: "CheckVocabularyContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Derive::Relay::Record::Claim::RecordClaimContainer",

		CanonicalName: "RecordClaimContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Derive::Relay::Record::Entry::RecordEntryRowContainer",

		CanonicalName: "RecordEntryRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Derive::Relay::Record::Table::RecordTableContainer",

		CanonicalName: "RecordTableContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Relay::MainContext::SourceMainContextContainer",

		CanonicalName: "SourceMainContextContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveChannel::Channel::Extract::Table::ExtractTableContainer",

		CanonicalName: "ExtractTableContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveChannel::Channel::Project::Alias::ProjectAliasContainer",

		CanonicalName: "ProjectAliasContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveChannel::Channel::Project::Call::ProjectCallContainer",

		CanonicalName: "ProjectCallContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveChannel::Channel::Project::Event::ProjectEventRowContainer",

		CanonicalName: "ProjectEventRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveChannel::Channel::Project::Predicate::ProjectPredicateRowContainer",

		CanonicalName: "ProjectPredicateRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveChannel::Channel::Project::Relay::ProjectRelayContainer",

		CanonicalName: "ProjectRelayContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveChannel::Channel::Project::Route::ProjectRouteContainer",

		CanonicalName: "ProjectRouteContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveChannel::Channel::Project::Swallow::ProjectSwallowContainer",

		CanonicalName: "ProjectSwallowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveChannel::Channel::Project::Tier::ProjectTierContainer",

		CanonicalName: "ProjectTierContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveChannel::Channel::Route::ArtefactContainer",

		CanonicalName: "ArtefactContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveDiscard::Discard::Extract::Collector::ExtractCollectorContainer",

		CanonicalName: "ExtractCollectorContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveDiscard::Discard::Project::Record::ProjectRecordRowContainer",

		CanonicalName: "ProjectRecordRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveEditor::Editor::Extract::Contract::Found::ContractFoundContainer",

		CanonicalName: "ContractFoundContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveEditor::Editor::Extract::Import::Binding::ImportBindingContainer",

		CanonicalName: "ImportBindingContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveEditor::Editor::Extract::Import::Export::ImportExportContainer",

		CanonicalName: "ImportExportContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveEditor::Editor::Extract::Import::Import::ImportImportContainer",

		CanonicalName: "ImportImportContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveEditor::Editor::Extract::Import::Reexport::ImportReexportContainer",

		CanonicalName: "ImportReexportContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveEditor::Editor::Lower::Contract::Refusal::ContractRefusalContainer",

		CanonicalName: "ContractRefusalContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveEditor::Editor::Lower::Contract::Scope::ContractScopeRowContainer",

		CanonicalName: "ContractScopeRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveEditor::Editor::Project::Contract::Diagnostic::ContractDiagnosticContainer",

		CanonicalName: "ContractDiagnosticContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveEditor::Editor::Project::Contract::Fingerprint::ContractFingerprintContainer",

		CanonicalName: "ContractFingerprintContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveEditor::Editor::Project::Contract::GeneratorIdentity::ContractGeneratorIdentityContainer",

		CanonicalName: "ContractGeneratorIdentityContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveEditor::Editor::Project::Contract::Module::ContractModuleContainer",

		CanonicalName: "ContractModuleContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveEditor::Editor::Project::Contract::Projection::ContractProjectionContainer",

		CanonicalName: "ContractProjectionContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveEditor::Editor::Project::Contract::SourceIdentity::ContractSourceIdentityContainer",

		CanonicalName: "ContractSourceIdentityContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveEditor::Editor::Project::Contract::Span::ContractSpanContainer",

		CanonicalName: "ContractSpanContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveEditor::Editor::Project::Model::Field::ModelFieldContainer",

		CanonicalName: "ModelFieldContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveEditor::Editor::Project::Model::Operation::ModelOperationRowContainer",

		CanonicalName: "ModelOperationRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveEditor::Editor::Project::Model::Parameter::ModelParameterContainer",

		CanonicalName: "ModelParameterContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveEditor::Editor::Project::Model::RecordField::ModelRecordFieldContainer",

		CanonicalName: "ModelRecordFieldContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveEditor::Editor::Project::Model::Service::ModelServiceContainer",

		CanonicalName: "ModelServiceContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveEditor::Editor::Project::Model::Type::ProjectModelRowContainer",

		CanonicalName: "ProjectModelRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveEditor::Editor::Project::Model::Variant::ModelVariantContainer",

		CanonicalName: "ModelVariantContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveFactKeys::FactKeys::Compute::ArtifactsContainer",

		CanonicalName: "ArtifactsContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveFactKeys::FactKeys::Domain::InputContainer",

		CanonicalName: "InputContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveFactKeys::FactKeys::Domain::OutputContainer",

		CanonicalName: "OutputContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveHandler::Handler::Extract::Record::Wires::RecordWiresContainer",

		CanonicalName: "RecordWiresContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveHandler::Handler::Project::Call::ProjectCallContainer",

		CanonicalName: "ProjectCallContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveHandler::Handler::Project::Handler::ProjectHandlerRowContainer",

		CanonicalName: "ProjectHandlerRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveReverse::Reverse::Extract::Row::BindingGroup::RowBindingGroupContainer",

		CanonicalName: "RowBindingGroupContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveReverse::Reverse::Extract::Row::BindingRow::RowBindingRowContainer",

		CanonicalName: "RowBindingRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveReverse::Reverse::Extract::Row::KeyGroup::RowKeyGroupContainer",

		CanonicalName: "RowKeyGroupContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveReverse::Reverse::Extract::Row::KindGroup::RowKindGroupContainer",

		CanonicalName: "RowKindGroupContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveReverse::Reverse::Extract::Row::KindRow::RowKindRowContainer",

		CanonicalName: "RowKindRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveReverse::Reverse::Extract::Row::LegacyGroup::RowLegacyGroupContainer",

		CanonicalName: "RowLegacyGroupContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveReverse::Reverse::Project::Derived::Struct::ProjectDerivedContainer",

		CanonicalName: "ProjectDerivedContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveReverse::Reverse::Project::Policy::Binding::PolicyBindingContainer",

		CanonicalName: "PolicyBindingContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveReverse::Reverse::Project::Policy::Kind::PolicyKindRowContainer",

		CanonicalName: "PolicyKindRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveReverse::Reverse::Project::Policy::Struct::ProjectPolicyContainer",

		CanonicalName: "ProjectPolicyContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveReverse::Reverse::Project::Protocol::Proxy::ProtocolProxyContainer",

		CanonicalName: "ProtocolProxyContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveReverse::Reverse::Project::Protocol::Shape::ProtocolShapeRowContainer",

		CanonicalName: "ProtocolShapeRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveReverse::Reverse::Project::Protocol::Struct::ProjectProtocolContainer",

		CanonicalName: "ProjectProtocolContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveReverse::Reverse::Project::Route::Fact::RouteFactContainer",

		CanonicalName: "RouteFactContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveReverse::Reverse::Project::Route::Struct::ProjectRouteContainer",

		CanonicalName: "ProjectRouteContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveReverse::Reverse::Protocol::Struct::ReverseProtocolRowContainer",

		CanonicalName: "ReverseProtocolRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveReverse::Reverse::Sender::Call::SenderCallContainer",

		CanonicalName: "SenderCallContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveReverse::Reverse::Sender::Found::SenderFoundContainer",

		CanonicalName: "SenderFoundContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveReverse::Reverse::Sender::Patterns::SenderPatternsContainer",

		CanonicalName: "SenderPatternsContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveRuntime::Runtime::Project::Entry::ProjectEntryRowContainer",

		CanonicalName: "ProjectEntryRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveRuntime::Runtime::Project::Resolution::ProjectResolutionContainer",

		CanonicalName: "ProjectResolutionContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveSkyChannel::SkyChannel::Extract::Helper::Helper::HelperHelperContainer",

		CanonicalName: "HelperHelperContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveSkyChannel::SkyChannel::Project::Channel::ProjectChannelRowContainer",

		CanonicalName: "ProjectChannelRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveSkyChannel::SkyChannel::Project::Emit::ProjectEmitContainer",

		CanonicalName: "ProjectEmitContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveSkyChannel::SkyChannel::Project::Listen::ProjectListenContainer",

		CanonicalName: "ProjectListenContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveTrack::Track::Project::Domain::ProjectDomainContainer",

		CanonicalName: "ProjectDomainContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveTrack::Track::Project::Selection::ProjectSelectionContainer",

		CanonicalName: "ProjectSelectionContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenContract::Contract::Families::Fold::ReportContainer",

		CanonicalName: "ReportContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenContract::Contract::Model::FieldContainer",

		CanonicalName: "FieldContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenContract::Contract::Model::PinContainer",

		CanonicalName: "PinContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenContract::Contract::Model::Type_DefContainer",

		CanonicalName: "Type_DefContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenContract::Contract::Model::OutputsContainer",

		CanonicalName: "OutputsContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenContract::Contract::Model::OutputContainer",

		CanonicalName: "OutputContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenIdentity::Identity::Typed::IdentityTypedContainer",

		CanonicalName: "IdentityTypedContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenIdentity::Identity::Vocabulary::Facts::Tests::KeyRowContainer",

		CanonicalName: "KeyRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenIdentity::Identity::Vocabulary::Facts::Tests::IDRowContainer",

		CanonicalName: "IDRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenIdentity::Identity::Vocabulary::Facts::Tests::ExtensionRowContainer",

		CanonicalName: "ExtensionRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenIdentity::Identity::Vocabulary::Facts::Tests::ContributionFactContainer",

		CanonicalName: "ContributionFactContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenIdentity::Identity::Vocabulary::Facts::Tests::SupplementalFactContainer",

		CanonicalName: "SupplementalFactContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenIdentity::Identity::Vocabulary::Facts::Tests::CategoriesContainer",

		CanonicalName: "CategoriesContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenLanguageFeatureSurface::LanguageFeatureSurface::Derive::PairContainer",

		CanonicalName: "PairContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenLanguageFeatureSurface::LanguageFeatureSurface::Derive::LanguageFeatureSurfaceDeriveContainer",

		CanonicalName: "LanguageFeatureSurfaceDeriveContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocolInference::ExceptionContainer",

		CanonicalName: "ExceptionContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocolInference::InferenceContainer",

		CanonicalName: "InferenceContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenObjectOwnership::ObjectOwnership::Families::DerivedContainer",

		CanonicalName: "DerivedContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenProduct::Product::Struct::CodegenProductProductContainer",

		CanonicalName: "CodegenProductProductContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenProtocol::Protocol::Row::HandlerRowContainer",

		CanonicalName: "HandlerRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenProtocol::Protocol::Row::MethodRowContainer",

		CanonicalName: "MethodRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenProtocol::Protocol::Row::DispatchRowContainer",

		CanonicalName: "DispatchRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenProtocol::Protocol::Row::GapRowContainer",

		CanonicalName: "GapRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenProtocol::Protocol::Rows::ProtocolRowsContainer",

		CanonicalName: "ProtocolRowsContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenProtocol::Protocol::Rows::DigestsContainer",

		CanonicalName: "DigestsContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenServices::Services::Record::BagKey::RecordBagKeyContainer",

		CanonicalName: "RecordBagKeyContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenServices::Services::Record::Derived::RecordDerivedContainer",

		CanonicalName: "RecordDerivedContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenServices::Services::Record::FactRef::RecordFactRefContainer",

		CanonicalName: "RecordFactRefContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenServices::Services::Record::Manifest::RecordManifestContainer",

		CanonicalName: "RecordManifestContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenServices::Services::Record::Member::RecordMemberContainer",

		CanonicalName: "RecordMemberContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenServices::Services::Record::Row::RecordRowRowContainer",

		CanonicalName: "RecordRowRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenServices::Services::Registry::Row::RegistryRowRowContainer",

		CanonicalName: "RegistryRowRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Gate::Checks::GateCheck",

		CanonicalName: "GateCheck",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Template::Docs::Verify::OutcomeContainer",

		CanonicalName: "OutcomeContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Template::Profiles::Source::PairingContainer",

		CanonicalName: "PairingContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Test::Impact::TestImpactRequest",

		CanonicalName: "TestImpactRequest",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Test::Impact::TestImpactSuite",

		CanonicalName: "TestImpactSuite",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Test::Impact::TestImpactPlan",

		CanonicalName: "TestImpactPlan",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Test::Impact::TestImpactSummary",

		CanonicalName: "TestImpactSummary",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Tools::Derive::TauriSurfaceInputContainer",

		CanonicalName: "TauriSurfaceInputContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Tools::Derive::RenderedFileContainer",

		CanonicalName: "RenderedFileContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Tools::Derive::TauriSurfaceOutputContainer",

		CanonicalName: "TauriSurfaceOutputContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Tools::Derive::BuildConfigurationInputContainer",

		CanonicalName: "BuildConfigurationInputContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Tools::Derive::BuildConfigurationOutputContainer",

		CanonicalName: "BuildConfigurationOutputContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Tools::Derive::NLSInputContainer",

		CanonicalName: "NLSInputContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Tools::Derive::NLSOutputContainer",

		CanonicalName: "NLSOutputContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::CapabilityPolicyContainer",

		CanonicalName: "CapabilityPolicyContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::RemotePolicyContainer",

		CanonicalName: "RemotePolicyContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::DescriptorContainer",

		CanonicalName: "DescriptorContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::CapabilityContainer",

		CanonicalName: "CapabilityContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::HandlerEntryContainer",

		CanonicalName: "HandlerEntryContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::RegisteredCommandContainer",

		CanonicalName: "RegisteredCommandContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::CommandDefinitionContainer",

		CanonicalName: "CommandDefinitionContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::ParsedPermissionsContainer",

		CanonicalName: "ParsedPermissionsContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::PermissionReferenceContainer",

		CanonicalName: "PermissionReferenceContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::PermissionCatalogContainer",

		CanonicalName: "PermissionCatalogContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::ClassifiedPermissionContainer",

		CanonicalName: "ClassifiedPermissionContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::RedundantGrantContainer",

		CanonicalName: "RedundantGrantContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::PermissionValidationContainer",

		CanonicalName: "PermissionValidationContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::MIMERowContainer",

		CanonicalName: "MIMERowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::ArtifactsContainer",

		CanonicalName: "ArtifactsContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::ProfileProjectionContainer",

		CanonicalName: "ProfileProjectionContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::ProfileSurfaceContainer",

		CanonicalName: "ProfileSurfaceContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::ProfileManifestRowContainer",

		CanonicalName: "ProfileManifestRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::ValidationContainer",

		CanonicalName: "ValidationContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::ManifestArtifactContainer",

		CanonicalName: "ManifestArtifactContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::SurfaceManifestContainer",

		CanonicalName: "SurfaceManifestContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ToolsCore::NLS::Projection::PackageRowContainer",

		CanonicalName: "PackageRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ToolsCore::NLS::Projection::LocaleRowContainer",

		CanonicalName: "LocaleRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ToolsCore::NLS::Projection::LabelRowContainer",

		CanonicalName: "LabelRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ToolsCore::NLS::Projection::OutputFileContainer",

		CanonicalName: "OutputFileContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ToolsCore::NLS::Projection::OutputContainer",

		CanonicalName: "OutputContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenContract::Contract::Render::Container",

		CanonicalName: "Container",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenContract::Contract::Render::Kind",

		CanonicalName: "Kind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenContract::Contract::Render::NoticeID",

		CanonicalName: "NoticeID",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenLanguageFeatureSurface::LanguageFeatureSurface::Policy::TypeContainer",

		CanonicalName: "TypeContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocol::Policy::WireOverrideContainer",

		CanonicalName: "WireOverrideContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocol::Policy::LegacyWireRowContainer",

		CanonicalName: "LegacyWireRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocol::Policy::GuardValueContainer",

		CanonicalName: "GuardValueContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocol::Policy::ProviderIDOwnerValueContainer",

		CanonicalName: "ProviderIDOwnerValueContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocol::Policy::OwnershipExceptionContainer",

		CanonicalName: "OwnershipExceptionContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocol::Policy::RefreshRouteContainer",

		CanonicalName: "RefreshRouteContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocol::Policy::RawMethodContractContainer",

		CanonicalName: "RawMethodContractContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocol::Policy::PayloadShapeContainer",

		CanonicalName: "PayloadShapeContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocol::Policy::WireDerivationContainer",

		CanonicalName: "WireDerivationContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocol::Policy::OwnershipContainer",

		CanonicalName: "OwnershipContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocol::Policy::TypeContainer",

		CanonicalName: "TypeContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocolInference::MountainIndexContainer",

		CanonicalName: "MountainIndexContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenProtocol::Protocol::Policy::ProviderOverrideContainer",

		CanonicalName: "ProviderOverrideContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenProtocol::Protocol::Policy::TypeContainer",

		CanonicalName: "TypeContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenServices::Services::Registry::RenderRust::EntryContainer",

		CanonicalName: "EntryContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "CodegenTier::Output::Tier::Table::Capability::TableCapabilityContainer",

		CanonicalName: "TableCapabilityContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Registry::Ledger::RegistryLedgerRowContainer",

		CanonicalName: "RegistryLedgerRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Template::EnvironmentLayerDescriptor::Model::LayerContainer",

		CanonicalName: "LayerContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Template::EnvironmentLayerDescriptor::Model::Inventory_LayerContainer",

		CanonicalName: "Inventory_LayerContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Template::Profiles::Resolve::ResolvedContainer",

		CanonicalName: "ResolvedContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Tools::TauriPatchBoundary::ForkContainer",

		CanonicalName: "ForkContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ConfigurationCore::Binary::Notarize::NotarizeMacOSContainer",

		CanonicalName: "NotarizeMacOSContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ConfigurationCore::Binary::Sign::Linux::SignLinuxContainer",

		CanonicalName: "SignLinuxContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ConfigurationCore::Binary::Sign::MacOS::SignMacOSRowContainer",

		CanonicalName: "SignMacOSRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ConfigurationCore::Binary::Sign::Windows::SignWindowsContainer",

		CanonicalName: "SignWindowsContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ConfigurationCore::Binary::Sign::BinarySignContainer",

		CanonicalName: "BinarySignContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ConfigurationCore::Binary::Updater::BinaryUpdaterContainer",

		CanonicalName: "BinaryUpdaterContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ConfigurationCore::Binary::ConfigurationCoreBinaryContainer",

		CanonicalName: "ConfigurationCoreBinaryContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ConfigurationCore::CLI::ConfigurationCoreCLIContainer",

		CanonicalName: "ConfigurationCoreCLIContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ConfigurationCore::Environment::Info::EnvironmentInfoContainer",

		CanonicalName: "EnvironmentInfoContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ConfigurationCore::Environment::Inventory::EnvironmentInventoryContainer",

		CanonicalName: "EnvironmentInventoryContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ConfigurationCore::Feature::ConfigurationCoreFeatureContainer",

		CanonicalName: "ConfigurationCoreFeatureContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ConfigurationCore::Template::ConfigurationCoreTemplateContainer",

		CanonicalName: "ConfigurationCoreTemplateContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DocumentationCore::Scope::DocumentationScopeContainer",

		CanonicalName: "DocumentationScopeContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Facts::Proactor::OptionsContainer",

		CanonicalName: "OptionsContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Facts::Proactor::CountersContainer",

		CanonicalName: "CountersContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Facts::Proactor::RecordContainer",

		CanonicalName: "RecordContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Facts::Proactor::SnapshotContainer",

		CanonicalName: "SnapshotContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Facts::Proactor::HandleContainer",

		CanonicalName: "HandleContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "FeatureCore::Model::FeatureDefContainer",

		CanonicalName: "FeatureDefContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "FeatureCore::Model::CapabilityDefContainer",

		CanonicalName: "CapabilityDefContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "FeatureCore::Model::SnapshotFeatureContainer",

		CanonicalName: "SnapshotFeatureContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "FeatureCore::Model::ConformanceHookContainer",

		CanonicalName: "ConformanceHookContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "FeatureCore::Model::FeatureSnapshotContainer",

		CanonicalName: "FeatureSnapshotContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "FeatureCore::Model::InvariantRowContainer",

		CanonicalName: "InvariantRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "FeatureCore::Model::GapRowContainer",

		CanonicalName: "GapRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "FeatureCore::Model::CountsRowContainer",

		CanonicalName: "CountsRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "FeatureCore::Model::CoreContainer",

		CanonicalName: "CoreContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "FeatureCore::Model::FeatureRowContainer",

		CanonicalName: "FeatureRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "FeatureCore::Model::CapabilityRowContainer",

		CanonicalName: "CapabilityRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "FeatureCore::Registry::TierFeatureRowContainer",

		CanonicalName: "TierFeatureRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Format::Exclusion::Model::RuleContainer",

		CanonicalName: "RuleContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Format::Model::Report::ModelReportRowContainer",

		CanonicalName: "ModelReportRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Format::Outcome::FormatOutcomeRowContainer",

		CanonicalName: "FormatOutcomeRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Format::Rule::Blank::Rust::Support::Scan::Mid::ScanMidContainer",

		CanonicalName: "ScanMidContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Format::Target::TargetContainer",

		CanonicalName: "TargetContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Icon::Set::IconSetContainer",

		CanonicalName: "IconSetContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Icon::Set::ReportContainer",

		CanonicalName: "ReportContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Icon::SVG::RecipeContainer",

		CanonicalName: "RecipeContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Implementation::Implementation::Declared::InputContainer",

		CanonicalName: "InputContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Implementation::Implementation::Record::Document::Ledger::DocumentLedgerContainer",

		CanonicalName: "DocumentLedgerContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Implementation::Implementation::Record::Document::ModuleTree::DocumentModuleTreeContainer",

		CanonicalName: "DocumentModuleTreeContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Implementation::Implementation::Record::Document::Source::DocumentSourceRowContainer",

		CanonicalName: "DocumentSourceRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Implementation::Implementation::Record::State::Candidate::StateCandidateContainer",

		CanonicalName: "StateCandidateContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Implementation::Implementation::Record::State::Completed::StateCompletedContainer",

		CanonicalName: "StateCompletedContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Implementation::Implementation::Record::State::Counts::StateCountsRowContainer",

		CanonicalName: "StateCountsRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Implementation::Implementation::Record::State::Flight::StateFlightContainer",

		CanonicalName: "StateFlightContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Implementation::Implementation::Record::State::Row::StateRowRowContainer",

		CanonicalName: "StateRowRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Implementation::Implementation::Record::State::StateRow::StateStateRowRowContainer",

		CanonicalName: "StateStateRowRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Implementation::Implementation::Record::State::Transition::StateTransitionContainer",

		CanonicalName: "StateTransitionContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Implementation::Implementation::Record::State::Verification::StateVerificationContainer",

		CanonicalName: "StateVerificationContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Implementation::Implementation::Record::Table::RestProxyRow::TableRestProxyRowContainer",

		CanonicalName: "TableRestProxyRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Implementation::Implementation::Record::Table::RestSurfaceRow::TableRestSurfaceRowContainer",

		CanonicalName: "TableRestSurfaceRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Intake::CLI::Root::CLIRootRowContainer",

		CanonicalName: "CLIRootRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Intake::Record::Client::RecordClientContainer",

		CanonicalName: "RecordClientContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Intake::Record::ConsumerProjection::RecordConsumerProjectionContainer",

		CanonicalName: "RecordConsumerProjectionContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Intake::Record::Context::RecordContextRowContainer",

		CanonicalName: "RecordContextRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Intake::Record::Observation::RecordObservationContainer",

		CanonicalName: "RecordObservationContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Intake::Record::Offer::RecordOfferContainer",

		CanonicalName: "RecordOfferContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Knowledge::Database::TypeContainer",

		CanonicalName: "TypeContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Knowledge::Reader::TypeContainer",

		CanonicalName: "TypeContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Knowledge::ReadOnly::TypeContainer",

		CanonicalName: "TypeContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Knowledge::Record::Artefact::TypeContainer",

		CanonicalName: "TypeContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Knowledge::Record::Clock::TypeContainer",

		CanonicalName: "TypeContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Knowledge::Record::Metadata::TypeContainer",

		CanonicalName: "TypeContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Knowledge::Record::Receipt::TypeContainer",

		CanonicalName: "TypeContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Knowledge::Record::Reconciliation::TypeContainer",

		CanonicalName: "TypeContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "KnowledgeCore::Dispatch::Outcome::DispatchOutcomeRowContainer",

		CanonicalName: "DispatchOutcomeRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "KnowledgeCore::Duplicate::Group::DuplicateGroupContainer",

		CanonicalName: "DuplicateGroupContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "KnowledgeCore::Round::Outcome::RoundOutcomeRowContainer",

		CanonicalName: "RoundOutcomeRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Manifest::Cargo::Entry::CargoEntryRowContainer",

		CanonicalName: "CargoEntryRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Manifest::Cargo::File::CargoFileContainer",

		CanonicalName: "CargoFileContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Manifest::ManifestManifestContainer",

		CanonicalName: "ManifestManifestContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Manifest::NPM::Entry::NPMEntryRowContainer",

		CanonicalName: "NPMEntryRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Manifest::NPM::File::NPMFileRowContainer",

		CanonicalName: "NPMFileRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Manual::Model::CatalogContainer",

		CanonicalName: "CatalogContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Manual::Model::IconEntryContainer",

		CanonicalName: "IconEntryContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Manual::Model::DimensionsContainer",

		CanonicalName: "DimensionsContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Manual::Model::PresetContainer",

		CanonicalName: "PresetContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Manual::Model::ProfileContainer",

		CanonicalName: "ProfileContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Manual::Model::FlavorContainer",

		CanonicalName: "FlavorContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Manual::Model::ShellContainer",

		CanonicalName: "ShellContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Manual::Pages::PageContainer",

		CanonicalName: "PageContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Oracle::Origin::Git::OriginGitContainer",

		CanonicalName: "OriginGitContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Oracle::Origin::Working::OriginWorkingContainer",

		CanonicalName: "OriginWorkingContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Oracle::Record::Declaration::RecordDeclarationContainer",

		CanonicalName: "RecordDeclarationContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Oracle::Record::Evidence::RecordEvidenceContainer",

		CanonicalName: "RecordEvidenceContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Oracle::Record::Member::RecordMemberContainer",

		CanonicalName: "RecordMemberContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Oracle::Record::Parameter::RecordParameterContainer",

		CanonicalName: "RecordParameterContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Oracle::Record::Report::RecordReportRowContainer",

		CanonicalName: "RecordReportRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Oracle::Scan::Corpus::ScanCorpusContainer",

		CanonicalName: "ScanCorpusContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Oracle::Scan::Import::ScanImportContainer",

		CanonicalName: "ScanImportContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Oracle::Scan::Proxy::ScanProxyContainer",

		CanonicalName: "ScanProxyContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Oracle::Scan::Skip::ScanSkipContainer",

		CanonicalName: "ScanSkipContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "PerformanceCore::Model::BenchmarkContainer",

		CanonicalName: "BenchmarkContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "PerformanceDocumentation::Why_RowContainer",

		CanonicalName: "Why_RowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "PerformanceDocumentation::RowContainer",

		CanonicalName: "RowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "PerformanceDocumentation::CollectorContainer",

		CanonicalName: "CollectorContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Query::Demand::Contract::Demand::ContractDemandContainer",

		CanonicalName: "ContractDemandContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Query::Demand::Contract::Reply::ContractReplyContainer",

		CanonicalName: "ContractReplyContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Query::Demand::Contract::Request::ContractRequestRowContainer",

		CanonicalName: "ContractRequestRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Query::Demand::Session::DemandSessionContainer",

		CanonicalName: "DemandSessionContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Query::Input::QueryInputRowContainer",

		CanonicalName: "QueryInputRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Release::ReleaseReleaseContainer",

		CanonicalName: "ReleaseReleaseContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Release::Member::ReleaseMemberContainer",

		CanonicalName: "ReleaseMemberContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Repository::Gitlink::Declare::Module::Model::Document::ModelDocumentContainer",

		CanonicalName: "ModelDocumentContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Repository::Gitlink::Declare::Module::Model::Outcome::ModelOutcomeRowContainer",

		CanonicalName: "ModelOutcomeRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Repository::Gitlink::Declare::Module::Model::Section::ModelSectionContainer",

		CanonicalName: "ModelSectionContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Repository::Gitlink::Declare::Submodule::DeclareSubmoduleContainer",

		CanonicalName: "DeclareSubmoduleContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Repository::Gitlink::Sync::Init::Counts::InitCountsRowContainer",

		CanonicalName: "InitCountsRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Repository::RepositoryRepositoryContainer",

		CanonicalName: "RepositoryRepositoryContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Repository::Read::State::Change::StateChangeContainer",

		CanonicalName: "StateChangeContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Repository::Read::State::Report::StateReportRowContainer",

		CanonicalName: "StateReportRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Repository::Upkeep::Mirror::Rebase::Model::Distance::ModelDistanceContainer",

		CanonicalName: "ModelDistanceContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Repository::Upkeep::Settings::Setting::Model::Call::ModelCallContainer",

		CanonicalName: "ModelCallContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Runtime::Runtime::Command::Output::CommandOutputRowContainer",

		CanonicalName: "CommandOutputRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Runtime::Runtime::Command::Supervise::Decision::SuperviseDecisionRowContainer",

		CanonicalName: "SuperviseDecisionRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Runtime::Runtime::Command::Supervise::Policy::SupervisePolicyContainer",

		CanonicalName: "SupervisePolicyContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Runtime::Runtime::Walk::Entry::WalkEntryRowContainer",

		CanonicalName: "WalkEntryRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Runtime::Runtime::Walk::Found::WalkFoundContainer",

		CanonicalName: "WalkFoundContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Adapter::CDP::TargetContainer",

		CanonicalName: "TargetContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Adapter::CDP::Console_EntryContainer",

		CanonicalName: "Console_EntryContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Adapter::CDP::Exception_EntryContainer",

		CanonicalName: "Exception_EntryContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Adapter::CDP::Log_EntryContainer",

		CanonicalName: "Log_EntryContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Adapter::CDP::EventsContainer",

		CanonicalName: "EventsContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Adapter::CDP::EvaluationContainer",

		CanonicalName: "EvaluationContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Adapter::CDP::ClientContainer",

		CanonicalName: "ClientContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Adapter::HTTP::FetchedContainer",

		CanonicalName: "FetchedContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Adapter::Packaged::RequestContainer",

		CanonicalName: "RequestContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Adapter::Process::CompletedContainer",

		CanonicalName: "CompletedContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Adapter::Process::OwnedContainer",

		CanonicalName: "OwnedContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Adapter::REPL::ReplyContainer",

		CanonicalName: "ReplyContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Adapter::REPL::ClientContainer",

		CanonicalName: "ClientContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Assertion::EvidenceContainer",

		CanonicalName: "EvidenceContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Assertion::Outcome_SummaryContainer",

		CanonicalName: "Outcome_SummaryContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Assertion::OutcomeContainer",

		CanonicalName: "OutcomeContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Cache::VerdictContainer",

		CanonicalName: "VerdictContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Fixture::Extension::Snapshot_GuardContainer",

		CanonicalName: "Snapshot_GuardContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Fixture::Extension::StagedContainer",

		CanonicalName: "StagedContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Fixture::Git::OptionsContainer",

		CanonicalName: "OptionsContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Fixture::Git::RepositoryContainer",

		CanonicalName: "RepositoryContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Fixture::OptionsContainer",

		CanonicalName: "OptionsContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Fixture::WorkspaceContainer",

		CanonicalName: "WorkspaceContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Fixture::LeaseContainer",

		CanonicalName: "LeaseContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Log::Analyze::ActivationContainer",

		CanonicalName: "ActivationContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Log::Analyze::CountsContainer",

		CanonicalName: "CountsContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Log::Analyze::Whole_CountsContainer",

		CanonicalName: "Whole_CountsContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Log::Analyze::AnalysisContainer",

		CanonicalName: "AnalysisContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Log::Header::HeaderContainer",

		CanonicalName: "HeaderContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Log::Locate::OptionsContainer",

		CanonicalName: "OptionsContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Log::Locate::EnvironmentContainer",

		CanonicalName: "EnvironmentContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Log::Locate::Cocoon_CandidateContainer",

		CanonicalName: "Cocoon_CandidateContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Log::Locate::Cocoon_InitContainer",

		CanonicalName: "Cocoon_InitContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Log::Locate::PointerContainer",

		CanonicalName: "PointerContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Log::Locate::Header_ValueContainer",

		CanonicalName: "Header_ValueContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Log::Locate::Log_EntryContainer",

		CanonicalName: "Log_EntryContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Log::Locate::LocatedContainer",

		CanonicalName: "LocatedContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Log::Segment::StartContainer",

		CanonicalName: "StartContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Log::Segment::Activation_EventContainer",

		CanonicalName: "Activation_EventContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Log::Segment::Failed_ActivationContainer",

		CanonicalName: "Failed_ActivationContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Log::Segment::Provider_FailureContainer",

		CanonicalName: "Provider_FailureContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Log::Segment::Duplicate_RegistrationContainer",

		CanonicalName: "Duplicate_RegistrationContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Log::Segment::Proposal_ViolationContainer",

		CanonicalName: "Proposal_ViolationContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Log::Segment::Error_LineContainer",

		CanonicalName: "Error_LineContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Log::Segment::SegmentContainer",

		CanonicalName: "SegmentContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Log::Slice::SliceContainer",

		CanonicalName: "SliceContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Log::SummaryContainer",

		CanonicalName: "SummaryContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Model::StepContainer",

		CanonicalName: "StepContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Model::DefinitionContainer",

		CanonicalName: "DefinitionContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::ProductionParity::Binding::RequestContainer",

		CanonicalName: "RequestContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::ProductionParity::Binding::GateContainer",

		CanonicalName: "GateContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::ProductionParity::Environment::PortsContainer",

		CanonicalName: "PortsContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::ProductionParity::Environment::GateContainer",

		CanonicalName: "GateContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::ProductionParity::Tests::OptionsContainer",

		CanonicalName: "OptionsContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Report::Markdown::EntryContainer",

		CanonicalName: "EntryContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Report::Markdown::DocumentContainer",

		CanonicalName: "DocumentContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Report::SummaryContainer",

		CanonicalName: "SummaryContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Report::Step_ResultContainer",

		CanonicalName: "Step_ResultContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Report::Scenario_ReferenceContainer",

		CanonicalName: "Scenario_ReferenceContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Report::ReportContainer",

		CanonicalName: "ReportContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Runner::ContextContainer",

		CanonicalName: "ContextContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Scenario::Runner::Run_ResultContainer",

		CanonicalName: "Run_ResultContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Serve::MapPath::CandidateContainer",

		CanonicalName: "CandidateContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Serve::ParseArgument::OptionsContainer",

		CanonicalName: "OptionsContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Serve::Request::RequestContainer",

		CanonicalName: "RequestContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::Analysis::ServiceGraphAnalysisContainer",

		CanonicalName: "ServiceGraphAnalysisContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::Bag::ServiceGraphBagContainer",

		CanonicalName: "ServiceGraphBagContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::Derive::InputContainer",

		CanonicalName: "InputContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::DisabledImpactEntry::ServiceGraphDisabledImpactEntryContainer",

		CanonicalName: "ServiceGraphDisabledImpactEntryContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::Graph::ServiceGraphGraphRowContainer",

		CanonicalName: "ServiceGraphGraphRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::Model::ImportBindingContainer",

		CanonicalName: "ImportBindingContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::Model::CallContainer",

		CanonicalName: "CallContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::Model::CollectionCallContainer",

		CanonicalName: "CollectionCallContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::Model::RegistrationContainer",

		CanonicalName: "RegistrationContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::Model::UnresolvedContainer",

		CanonicalName: "UnresolvedContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::Model::DynamicContainer",

		CanonicalName: "DynamicContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::Model::UnusedRegistrationContainer",

		CanonicalName: "UnusedRegistrationContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::Model::UnusedServiceContainer",

		CanonicalName: "UnusedServiceContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::Model::DynamicOnlyServiceContainer",

		CanonicalName: "DynamicOnlyServiceContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::Model::DuplicateModuleContainer",

		CanonicalName: "DuplicateModuleContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::Model::DuplicateContainer",

		CanonicalName: "DuplicateContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::Model::MultiRegistrantContainer",

		CanonicalName: "MultiRegistrantContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::Model::ExposedContainer",

		CanonicalName: "ExposedContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::Model::TauriProviderContainer",

		CanonicalName: "TauriProviderContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::Model::MissingProviderContainer",

		CanonicalName: "MissingProviderContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::Model::FindingContainer",

		CanonicalName: "FindingContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::Options::ServiceGraphOptionsRowContainer",

		CanonicalName: "ServiceGraphOptionsRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::ParseFile::ParsedContainer",

		CanonicalName: "ParsedContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::Profile::ServiceGraphProfileContainer",

		CanonicalName: "ServiceGraphProfileContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::ProfileResult::PruneCandidateContainer",

		CanonicalName: "PruneCandidateContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::ProfileResult::ServiceGraphProfileResultContainer",

		CanonicalName: "ServiceGraphProfileResultContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::Result::ServiceGraphResultRowContainer",

		CanonicalName: "ServiceGraphResultRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::Summary::FactsSummaryContainer",

		CanonicalName: "FactsSummaryContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::Summary::WorkbenchSummaryContainer",

		CanonicalName: "WorkbenchSummaryContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::Summary::BagSummaryContainer",

		CanonicalName: "BagSummaryContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::Summary::TauriSummaryContainer",

		CanonicalName: "TauriSummaryContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::Summary::ServiceGraphSummaryRowContainer",

		CanonicalName: "ServiceGraphSummaryRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ServiceGraph::Tauri::ServiceGraphTauriContainer",

		CanonicalName: "ServiceGraphTauriContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "TemplateCore::Model::TemplateCoreModelRowContainer",

		CanonicalName: "TemplateCoreModelRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "TemplateCore::TsconfigCheck::Model::TsconfigCheckModelRowContainer",

		CanonicalName: "TsconfigCheckModelRowContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Transfer::File::TransferFileContainer",

		CanonicalName: "TransferFileContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Transfer::TransferTransferContainer",

		CanonicalName: "TransferTransferContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "VerificationMatrix::Model::Gate_ReferenceContainer",

		CanonicalName: "Gate_ReferenceContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "VerificationMatrix::Model::Gate_InputContainer",

		CanonicalName: "Gate_InputContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "VerificationMatrix::Model::Test_ReferenceContainer",

		CanonicalName: "Test_ReferenceContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "VerificationMatrix::Model::Negative_ControlContainer",

		CanonicalName: "Negative_ControlContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "VerificationMatrix::Model::Evidence_ReferenceContainer",

		CanonicalName: "Evidence_ReferenceContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "VerificationMatrix::Model::Probe_ReferenceContainer",

		CanonicalName: "Probe_ReferenceContainer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Relay::MainContext::SourceMainContext",

		CanonicalName: "SourceMainContext",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Relay::Routes::Literals::RoutesLiterals",

		CanonicalName: "RoutesLiterals",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveEditor::Editor::Extract::Contract::Request::ProjectModelRow",

		CanonicalName: "ProjectModelRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveEditor::Editor::Extract::Projection::Extractor::ProjectModelRow",

		CanonicalName: "ProjectModelRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "DeriveEditor::Editor::Extract::Projection::PendingParameter::ProjectModelRow",

		CanonicalName: "ProjectModelRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Rust_Source::Token_Kind",

		CanonicalName: "Token_Kind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Rust_Source::Token_Row",

		CanonicalName: "Token_Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Check::Connective_Match_Arms::Match_Arm_Duplicate",

		CanonicalName: "Match_Arm_Duplicate",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Check::Store_Domain_Names::Domain_Name",

		CanonicalName: "Domain_Name",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Check::Store_Seal_Scratch::Seal_Pattern",

		CanonicalName: "Seal_Pattern",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Validate::Check::Store_Seal_Scratch::Allowed_Seal",

		CanonicalName: "Allowed_Seal",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
];
