//! # Carrier::Ontology::Migration::Manifest::Rest: Element/Rest declaration shard
//!
//! ## Contract
//!
//! - Static authored migration rows for first-party type declarations owned by
//!   Element/Rest.
//! - Rows are typed `CuratedEntry` values referencing classification groups
//!   in `Classification::GROUPS`.
//!
//! ## Limits
//!
//! - Data only; registry/validation live in Registry/Validation.
use super::super::CuratedEntry;

pub static CURATED: &[CuratedEntry::Struct] = &[
	CuratedEntry::Struct {
		ID: "Rest::Configuration::Build::Cache::Tests::Fixture",

		CanonicalName: "Fixture",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Configuration::Build::Cache::Context",

		CanonicalName: "Context",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Context",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Configuration::Build::Cache::Key",

		CanonicalName: "Key",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Configuration::Build::Cache::Payload",

		CanonicalName: "Payload",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Configuration::Build::Cache::Entry",

		CanonicalName: "Entry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Configuration::Build::Cache::Decision",

		CanonicalName: "Decision",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Configuration::Build::Cache::Session",

		CanonicalName: "Session",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Configuration::Build::Cache::Tree_Session",

		CanonicalName: "Tree_Session",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Configuration::Build::Cache::Bundle_Load",

		CanonicalName: "Bundle_Load",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Apply::Configured::File_Result",

		CanonicalName: "File_Result",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Apply::Policy::Struct",

		CanonicalName: "ApplyPolicy",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Constraint_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Apply::Refusal::Struct",

		CanonicalName: "ApplyRefusal",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Apply::Report::Struct",

		CanonicalName: "ApplyReportRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Artifact::Copy::Step::Enum",

		CanonicalName: "CopyStepEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Artifact::Model::Candidate::Struct",

		CanonicalName: "ModelCandidateRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Artifact::Model::Outcome::Enum",

		CanonicalName: "ModelOutcomeEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Boundary::Summary::Type",

		CanonicalName: "BoundarySummaryType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Bundle::Builder::Emit::Whole::Concatenate::Chunk",

		CanonicalName: "Chunk",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Bundle::Builder::Struct",

		CanonicalName: "BundleBuilder",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Bundle::Entry::Struct",

		CanonicalName: "BundleEntryRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Bundle::Manifest::Model::Asset::Struct",

		CanonicalName: "ModelAsset",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Bundle::Manifest::Model::Inputs::Struct",

		CanonicalName: "ModelInputs",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Bundle::Manifest::Model::Manifest::Struct",

		CanonicalName: "ModelManifest",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Bundle::Manifest::Model::Producer::Struct",

		CanonicalName: "ModelProducer",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Bundle::Manifest::Model::Request::Struct",

		CanonicalName: "ModelRequestRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Bundle::Manifest::Model::Runtime::Struct",

		CanonicalName: "ModelRuntime",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Bundle::Mode::Enum",

		CanonicalName: "BundleModeEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Bundle::Outcome::Struct",

		CanonicalName: "BundleOutcomeRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Bundle::Rolldown::Struct",

		CanonicalName: "BundleRolldown",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Bundle::Workbench::Variant::BundleVariantKind",

		CanonicalName: "BundleVariantKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Bundler::Cache::Tests::Fixture",

		CanonicalName: "Fixture",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Bundler::Cache::Reason",

		CanonicalName: "Reason",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Bundler::Cache::Decision",

		CanonicalName: "Decision",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Bundler::Cache::Session",

		CanonicalName: "Session",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Bundler::Cache::Counters",

		CanonicalName: "Counters",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Bundler::Cache::Stats",

		CanonicalName: "Stats",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Bundler::Cache::Archive",

		CanonicalName: "Archive",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Bundler::Options::Struct",

		CanonicalName: "BundlerOptionsRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::CLI::Parser::Registry::Flag",

		CanonicalName: "Flag",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::CLI::Parser::Registry::Verb_Flag",

		CanonicalName: "Verb_Flag",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::CLI::Parser::Registry::Verb",

		CanonicalName: "Verb",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::CLI::Parser::Root::Struct",

		CanonicalName: "ParserRootRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::CLI::Parser::Verb::Enum",

		CanonicalName: "ParserVerbEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::CLI::Path::Entry::Struct",

		CanonicalName: "PathEntryRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::CLI::Path::Options::Struct",

		CanonicalName: "PathOptionsRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::CLI::Run::Build::Bundle::Struct",

		CanonicalName: "BuildBundle",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Group_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::CLI::Run::Build::Compile::Struct",

		CanonicalName: "BuildCompileRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::CLI::Run::Build::Watch::Live::Struct",

		CanonicalName: "WatchLive",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::CLI::Run::Build::Watch::Mount::Struct",

		CanonicalName: "WatchMount",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::CLI::Run::Build::Watch::Pipeline::Kind::Enum",

		CanonicalName: "PipelineKindEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::CLI::Run::Build::Watch::Pipeline::Runner",

		CanonicalName: "Runner",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::CLI::Run::Build::Watch::Reload::Session::Server::Struct",

		CanonicalName: "SessionServer",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::CLI::Run::Build::Watch::Reload::Session::State::Struct",

		CanonicalName: "SessionStateRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::CLI::Run::Build::Watch::Root::Package::Struct",

		CanonicalName: "RootPackageRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Group_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::CLI::Run::Build::Watch::Struct",

		CanonicalName: "BuildWatch",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::CLI::Run::Build::WorkbenchBundle::Struct",

		CanonicalName: "BuildWorkbenchBundle",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Group_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::CLI::Run::Inspect::Fact::SidePass::Pass",

		CanonicalName: "Pass",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::CLI::Run::Inspect::Fact::SidePass::Outcome",

		CanonicalName: "Outcome",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::CLI::Run::Inspect::Fact::SidePassCache::Kind",

		CanonicalName: "Kind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::CLI::Run::Inspect::Fact::SidePassCache::Decision",

		CanonicalName: "Decision",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::CLI::Run::Inspect::Fact::SidePassCache::Summary",

		CanonicalName: "Summary",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::CLI::Run::Inspect::Fact::SidePassCache::Counters",

		CanonicalName: "Counters",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::CLI::Run::Inspect::Fact::Stage::Decision",

		CanonicalName: "Decision",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Compiler::Lifecycle::Run::Diagnostic::Struct",

		CanonicalName: "RunDiagnostic",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Signal_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Compiler::Lifecycle::Run::Failure::Enum",

		CanonicalName: "RunFailure",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Compiler::Lifecycle::Run::Rebase::Context::Struct",

		CanonicalName: "RebaseContextRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Context_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Compiler::Lifecycle::Run::Summary::Struct",

		CanonicalName: "RunSummaryRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Compiler::Lifecycle::Watch::Actual::Struct",

		CanonicalName: "WatchActual",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Compiler::Lifecycle::Watch::Poll::Stamp",

		CanonicalName: "Stamp",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Compiler::Lifecycle::Watch::Rebuild::Trait",

		CanonicalName: "WatchRebuild",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Compiler::Lifecycle::Watch::Scope::Struct",

		CanonicalName: "WatchScopeRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Scope_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Compiler::Lifecycle::Watch::Test::Capture",

		CanonicalName: "Capture",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Compiler::Lifecycle::Watch::Test::Broken",

		CanonicalName: "Broken",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Compiler::Lifecycle::Watch::Test::Recorded",

		CanonicalName: "Recorded",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Compiler::Lifecycle::Watch::Test::Unrunnable",

		CanonicalName: "Unrunnable",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Compiler::Metric::Struct",

		CanonicalName: "CompilerMetric",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Compiler::Output::Emit::Struct",

		CanonicalName: "OutputEmit",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Emanation_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Compiler::Stage::Generate::Struct",

		CanonicalName: "StageGenerateRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Compiler::Struct",

		CanonicalName: "RestCompiler",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Configuration::ModuleFormat::Enum",

		CanonicalName: "ConfigurationModuleFormat",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Configuration::Request::Compile::Struct",

		CanonicalName: "RequestCompileRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Configuration::Request::Compiler::Struct",

		CanonicalName: "RequestCompilerRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Configuration::Request::Effective::Model::Declared::Struct",

		CanonicalName: "ModelDeclaredRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Configuration::Request::Effective::Model::Effective::Struct",

		CanonicalName: "ModelEffective",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Configuration::Request::Effective::Model::Origin::Enum",

		CanonicalName: "ModelOriginEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Configuration::Request::Profile::Struct",

		CanonicalName: "RequestProfile",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Configuration::Stage::Bundle::Struct",

		CanonicalName: "StageBundleRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Group_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Configuration::Stage::Generate::Struct",

		CanonicalName: "StageGenerateRowType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Configuration::Stage::NLS::Struct",

		CanonicalName: "StageNLS",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Configuration::Stage::Parse::Struct",

		CanonicalName: "StageParse",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Configuration::Stage::Transform::Struct",

		CanonicalName: "StageTransform",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Transformation_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Configuration::Stage::Worker::Struct",

		CanonicalName: "StageWorker",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Configure::EditContext::Collector::Struct",

		CanonicalName: "EditContextCollectorRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Configure::EditContext::Edit::Struct",

		CanonicalName: "EditContextEdit",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Configure::Selection::Struct",

		CanonicalName: "ConfigureSelection",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Configure::Subject::Enum",

		CanonicalName: "ConfigureSubject",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Configure::Terminal::Finder::Struct",

		CanonicalName: "TerminalFinderRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Coordinate::SourceByteOffset::Struct",

		CanonicalName: "CoordinateSourceByteOffset",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Coordinate::UTF16Offset::Struct",

		CanonicalName: "CoordinateUTF16Offset",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Define::Folding::Const::Enum",

		CanonicalName: "FoldingConst",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Define::Folding::Folder::Struct",

		CanonicalName: "FoldingFolder",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Define::Rewriting::Replacer::Struct",

		CanonicalName: "RewritingReplacer",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Define::Rule::Struct",

		CanonicalName: "DefineRuleRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Constraint_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Disable::Liveness::Candidate",

		CanonicalName: "Candidate",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Disable::Liveness::Verdict",

		CanonicalName: "Verdict",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Disable::Outcome::Enum",

		CanonicalName: "DisableOutcomeEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Disable::Selection::Struct",

		CanonicalName: "DisableSelectionRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Disable::Subject::Enum",

		CanonicalName: "DisableSubjectEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Exclude::BuiltIn::Decision",

		CanonicalName: "Decision",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Exclude::BuiltIn::Entry",

		CanonicalName: "Entry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Exclude::Exclusion::Struct",

		CanonicalName: "ExcludeExclusion",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Exclude::Kind::Enum",

		CanonicalName: "ExcludeKindEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Expose::Accessor::Report::Struct",

		CanonicalName: "AccessorReportRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Expose::Patch::Anchors::Struct",

		CanonicalName: "PatchAnchors",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Expose::Patch::Outcome::Enum",

		CanonicalName: "PatchOutcomeEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Extension::Builtin::Fn::Request",

		CanonicalName: "Request",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Extension::Builtin::Fn::Outcome",

		CanonicalName: "Outcome",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Extension::Builtin::Mode::Enum::Enum",

		CanonicalName: "BuiltinModeEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Extension::Builtin::Pin::Struct",

		CanonicalName: "BuiltinPin",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Extension::Catalog::Outcome::Struct",

		CanonicalName: "CatalogOutcomeRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Extension::Compile::Esm_Syntax::Detector",

		CanonicalName: "Detector",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Extension::Compile::Incremental::Plan",

		CanonicalName: "Plan",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Extension::Compile::Tests::Fixture",

		CanonicalName: "Fixture",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Extension::Compile::Pending_Tree",

		CanonicalName: "Pending_Tree",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Extension::Compile::Server_Tree",

		CanonicalName: "Server_Tree",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Extension::Manifest::Found::Struct",

		CanonicalName: "ManifestFound",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Extension::Packages::Incremental::Plan",

		CanonicalName: "Plan",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Extension::Packages::Tests::WorkingDirectory",

		CanonicalName: "WorkingDirectory",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Extension::Packages::Tests::Fixture",

		CanonicalName: "Fixture",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Extension::Webview::Schema::WebviewBundleKind",

		CanonicalName: "WebviewBundleKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Extension::Webview::Schema::WebviewGroupedBundleKind",

		CanonicalName: "WebviewGroupedBundleKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Extension::Webview::Schema::WebviewPdfCmapKind",

		CanonicalName: "WebviewPDFCmapKind",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Extension::Webview::Schema::WebviewPdfFontKind",

		CanonicalName: "WebviewPDFFontKind",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Extension::Webview::Entry",

		CanonicalName: "Entry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Extension::Webview::Grouped_Entry",

		CanonicalName: "Grouped_Entry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Analysis::Match::Collector::Struct",

		CanonicalName: "MatchCollectorRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Analysis::Match::Extract::Index::Struct",

		CanonicalName: "ExtractIndexRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Collection_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Analysis::Match::Helper::Helpers::Struct",

		CanonicalName: "HelperHelpers",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Analysis::Match::Helper::Site::Struct",

		CanonicalName: "HelperSite",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Analysis::Match::Helper::Site_Collector::Struct",

		CanonicalName: "HelperSite_Collector",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Analysis::Match::Hit::Struct",

		CanonicalName: "MatchHit",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Analysis::Mine::Collector::Struct",

		CanonicalName: "MineCollectorRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Analysis::Mine::Hit::Struct",

		CanonicalName: "MineHitRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Declaration::Commands::Collector::Struct",

		CanonicalName: "CommandsCollectorRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Declaration::Conditions::Collector::Struct",

		CanonicalName: "ConditionsCollectorRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Declaration::Schemas::Collector::Struct",

		CanonicalName: "SchemasCollectorRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Declaration::Services::Names_Collector::Struct",

		CanonicalName: "ServicesNames_Collector",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Family::Source_Kind",

		CanonicalName: "Source_Kind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Family::Source",

		CanonicalName: "Source",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Family::Family",

		CanonicalName: "Family",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Manifest::Count",

		CanonicalName: "Count",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Member::Consts::Collector::Struct",

		CanonicalName: "ConstsCollectorRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Member::Enums::Collector::Struct",

		CanonicalName: "EnumsCollectorRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Member::Events::Collector::Struct",

		CanonicalName: "EventsCollectorRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Member::Menus::Collector::Struct",

		CanonicalName: "MenusCollectorRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Member::Menus::Fields::Struct",

		CanonicalName: "MenusFieldsRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Member::StateFamilies::Collector::Struct",

		CanonicalName: "StateFamiliesCollectorRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Scan::Cache::Garbage_Collect::Reference",

		CanonicalName: "Reference",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Relation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Scan::Cache::Index::Entry",

		CanonicalName: "Entry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Scan::Cache::Migration::Report",

		CanonicalName: "Report",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Scan::Cache::Migration::Expected",

		CanonicalName: "Expected",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Scan::Cache::Record::Data",

		CanonicalName: "Data",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Scan::Cache::Record::Struct",

		CanonicalName: "CacheRecordRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Scan::Cache::Store::Session",

		CanonicalName: "Session",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Scan::History::Contract::Change::Struct",

		CanonicalName: "ContractChangeRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Scan::History::Contract::Cursor::Struct",

		CanonicalName: "ContractCursor",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Scan::History::Contract::Receipt::Struct",

		CanonicalName: "ContractReceipt",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Scan::History::Contract::Revision::Struct",

		CanonicalName: "ContractRevision",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Scan::History::Contract::TimelineRow::Struct",

		CanonicalName: "ContractTimelineRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Scan::Merge::SumCount",

		CanonicalName: "SumCount",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Scan::Merge::UnionSet",

		CanonicalName: "UnionSet",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Scan::Merge::AccumulateMined",

		CanonicalName: "AccumulateMined",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Scan::Outcome::Struct",

		CanonicalName: "ScanOutcomeRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Scan::Partial::Struct",

		CanonicalName: "ScanPartial",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Scan::Run::Source::Struct",

		CanonicalName: "RunSourceRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Property_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Scan::Run::With::NeverCombine",

		CanonicalName: "NeverCombine",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Scan::Symbols::Struct",

		CanonicalName: "ScanSymbols",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Stage::Stage",

		CanonicalName: "Stage",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Surface::ChannelCall::Collector::Struct",

		CanonicalName: "ChannelCallCollectorRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Surface::IPCRendererUse::Collector::Struct",

		CanonicalName: "IPCRendererUseCollectorRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Surface::VSCodeAPI::Collector::Struct",

		CanonicalName: "VSCodeAPICollectorRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Upstream::Compatibility::Category",

		CanonicalName: "Category",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Upstream::Compatibility::Change",

		CanonicalName: "Change",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Upstream::Compatibility::Member",

		CanonicalName: "Member",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Field",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Upstream::Compatibility::ChangeRow",

		CanonicalName: "ChangeRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Upstream::Compatibility::Decision",

		CanonicalName: "Decision",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Upstream::Compatibility::OverlayRow",

		CanonicalName: "OverlayRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Upstream::Compatibility::Snapshot",

		CanonicalName: "Snapshot",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Upstream::Compatibility::Overlay",

		CanonicalName: "Overlay",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Upstream::Compatibility::UpstreamFact",

		CanonicalName: "UpstreamFact",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Upstream::Compatibility::UpstreamFactKind",

		CanonicalName: "UpstreamFactKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Upstream::Compatibility::UpstreamRow",

		CanonicalName: "UpstreamRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Upstream::Constants::Row::Struct",

		CanonicalName: "ConstantsRowRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Upstream::Contribution::ConfigurationModel::Property",

		CanonicalName: "Property",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Field",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Upstream::Contribution::ConfigurationModel::DefaultRow",

		CanonicalName: "DefaultRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Upstream::Contribution::ConfigurationModel::Finding",

		CanonicalName: "Finding",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Upstream::Contribution::ConfigurationModel::Model",

		CanonicalName: "Model",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Upstream::Contribution::Projection::Command",

		CanonicalName: "Command",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Upstream::Contribution::Projection::Menu",

		CanonicalName: "Menu",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Upstream::Contribution::Projection::Keybinding",

		CanonicalName: "Keybinding",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Upstream::Contribution::Projection::When_Clause",

		CanonicalName: "When_Clause",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Upstream::Contribution::Projection::Configuration",

		CanonicalName: "Configuration",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Upstream::Contribution::Projection::View",

		CanonicalName: "View",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Upstream::Contribution::Projection::Activation",

		CanonicalName: "Activation",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Upstream::Contribution::Projection::Route_Row",

		CanonicalName: "Route_Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Upstream::Contribution::Projection::Model",

		CanonicalName: "Model",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Upstream::Contribution::Source::Extracted",

		CanonicalName: "Extracted",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Upstream::Contribution::Symbols::Resolved_Entry",

		CanonicalName: "Resolved_Entry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Upstream::Contribution::Symbols::Module",

		CanonicalName: "Module",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Namespace",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Upstream::Contribution::Symbols::Import_Binding",

		CanonicalName: "Import_Binding",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Link",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Upstream::Contribution::Symbols::Object_Key",

		CanonicalName: "Object_Key",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Upstream::Contribution::Symbols::Object_Entry",

		CanonicalName: "Object_Entry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Upstream::Contribution::Symbols::Index",

		CanonicalName: "Index",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Upstream::EffectClaims::Classify::Origin",

		CanonicalName: "Origin",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Upstream::EffectClaims::Classify::Classified",

		CanonicalName: "Classified",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Upstream::EffectClaims::Classify::Summary",

		CanonicalName: "Summary",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Upstream::EffectClaims::Classify::Finding",

		CanonicalName: "Finding",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Upstream::EffectClaims::Classify::Report",

		CanonicalName: "Report",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Upstream::EffectClaims::Classify::Expected",

		CanonicalName: "Expected",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Upstream::EffectClaims::Contract::Row::Struct",

		CanonicalName: "ContractRowRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Upstream::EffectClaims::Contract::WireRow::Struct",

		CanonicalName: "ContractWireRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Upstream::EffectClaims::Fn::Domain_Outcome",

		CanonicalName: "Domain_Outcome",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Upstream::EffectClaims::Parity::PolicyRow",

		CanonicalName: "PolicyRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Upstream::EffectClaims::Parity::ParitySnapshot",

		CanonicalName: "ParitySnapshot",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Upstream::EffectClaims::Syntax::Delegates::Seek",

		CanonicalName: "Seek",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Upstream::Identity::Upstream",

		CanonicalName: "Upstream",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Upstream::Schema::UpstreamIdentityKind",

		CanonicalName: "UpstreamIdentityKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Upstream::Schema::CompatibilityKind",

		CanonicalName: "CompatibilityKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Upstream::Schema::EffectClaimKind",

		CanonicalName: "EffectClaimKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Upstream::Schema::VSCodeProtocolKind",

		CanonicalName: "VSCodeProtocolKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Upstream::Schema::VSCodeSchemaKind",

		CanonicalName: "VSCodeSchemaKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Upstream::Schema::VSCodeAPIKind",

		CanonicalName: "VSCodeAPIKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Upstream::Schema::VSCodeDTSKind",

		CanonicalName: "VSCodeDTSKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Upstream::Schema::ConstantKind",

		CanonicalName: "ConstantKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Upstream::Schema::LifecyclePhaseKind",

		CanonicalName: "LifecyclePhaseKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Upstream::Schema::FactSnapshotKind",

		CanonicalName: "FactSnapshotKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Upstream::VSCodeSchema::Fn::Prepared",

		CanonicalName: "Prepared",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Upstream::VSCodeSchema::Write::Row",

		CanonicalName: "Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Fact::Upstream::VSCodeSchema::Write::Entry",

		CanonicalName: "Entry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Flavor::Enum",

		CanonicalName: "RestFlavor",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Hoist::Outcome::Enum",

		CanonicalName: "HoistOutcomeEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Identity::ModuleID::Struct",

		CanonicalName: "IdentityModuleID",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Semantic_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Identity::OperationID::Struct",

		CanonicalName: "IdentityOperationID",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Semantic_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Identity::ResourceID::Struct",

		CanonicalName: "IdentityResourceID",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Semantic_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Identity::Snapshot::Struct",

		CanonicalName: "IdentitySnapshotRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Identity::Space::Struct",

		CanonicalName: "IdentitySpace",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Identity::SymbolID::Struct",

		CanonicalName: "IdentitySymbolID",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Semantic_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Inline::Runtime::decorate::Decorator",

		CanonicalName: "Decorator",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Inline::Runtime::decorateMetadata::MetadataDecorator",

		CanonicalName: "MetadataDecorator",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Inline::Runtime::decorateMetadata::MetadataReflect",

		CanonicalName: "MetadataReflect",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Inline::Runtime::decorateParam::ParameterDecorator",

		CanonicalName: "ParameterDecorator",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Field",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Inline::Runtime::usingCtx::Disposable",

		CanonicalName: "Disposable",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Inline::Runtime::usingCtx::UsingScope",

		CanonicalName: "UsingScope",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Scope",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Insert::Outcome::Enum",

		CanonicalName: "InsertOutcomeEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Layout::Struct",

		CanonicalName: "RestLayoutRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Mangle::Collector::Struct",

		CanonicalName: "MangleCollectorRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Mangle::Fn::Renamer",

		CanonicalName: "Renamer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Modules::Installed::Candidate",

		CanonicalName: "Candidate",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Modules::Installed::Catalog",

		CanonicalName: "Catalog",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Modules::Manifest::Declared",

		CanonicalName: "Declared",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Modules::Package::Struct",

		CanonicalName: "ModulesPackageRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Group_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Modules::Place::Requirement",

		CanonicalName: "Requirement",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Modules::Place::Placement",

		CanonicalName: "Placement",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Modules::Place::Resolved",

		CanonicalName: "Resolved",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Modules::Place::Node",

		CanonicalName: "Node",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Modules::Place::Edge",

		CanonicalName: "Edge",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Link",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Modules::Place::Demand",

		CanonicalName: "Demand",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::NLS::Bundle::Struct",

		CanonicalName: "NLSBundleRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Group_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::NLS::Entry::Struct",

		CanonicalName: "NLSEntryRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::NLS::Extract::Contract::Key::Enum",

		CanonicalName: "ContractKeyEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::NLS::Extract::Contract::Module::Struct",

		CanonicalName: "ContractModuleRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Namespace_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::NLS::Extract::Visit::Keys::Struct",

		CanonicalName: "VisitKeys",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::NLS::Extract::Visit::Messages_Keys::Struct",

		CanonicalName: "VisitMessages_Keys",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::NLS::Extract::Visit::Module_Keys::Struct",

		CanonicalName: "VisitModule_Keys",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::NLS::Replace::Contract::Hit::Struct",

		CanonicalName: "ContractHitRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::NLS::Replace::Rewrite::Collector::Struct",

		CanonicalName: "RewriteCollectorRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Plan::ID::Type",

		CanonicalName: "PlanIDType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Semantic_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Plan::Pass::Struct",

		CanonicalName: "PlanPassRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Plan::Refusal::Enum",

		CanonicalName: "PlanRefusalEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Plan::Set::Type",

		CanonicalName: "PlanSet",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Collection_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Policy::Decision::Enum",

		CanonicalName: "PolicyDecisionEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Policy::Grant::Struct",

		CanonicalName: "PolicyGrant",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Policy::Schema::BuiltInOmissionKind",

		CanonicalName: "BuiltInOmissionKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Policy::Schema::ModulePruneKind",

		CanonicalName: "ModulePruneKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Policy::Schema::ModulePlatformKind",

		CanonicalName: "ModulePlatformKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Policy::Schema::ReachTopicKind",

		CanonicalName: "ReachTopicKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Policy::Schema::LeanDeltaKind",

		CanonicalName: "LeanDeltaKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Policy::Schema::TelemetryHostKind",

		CanonicalName: "TelemetryHostKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Policy::Schema::TelemetrySubpathKind",

		CanonicalName: "TelemetrySubpathKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Policy::Schema::ServiceWorkerEditKind",

		CanonicalName: "ServiceWorkerEditKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Policy::Schema::ExtensionEntrySourceKind",

		CanonicalName: "ExtensionEntrySourceKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Policy::Schema::ProductReplacementKind",

		CanonicalName: "ProductReplacementKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Policy::Schema::ServerServiceKind",

		CanonicalName: "ServerServiceKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Policy::Schema::ServerExcludeKind",

		CanonicalName: "ServerExcludeKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Policy::Schema::PayloadDisabledKind",

		CanonicalName: "PayloadDisabledKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Policy::Schema::RewriteOwnedModuleKind",

		CanonicalName: "RewriteOwnedModuleKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Policy::Schema::TestHarnessFileKind",

		CanonicalName: "TestHarnessFileKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Policy::Schema::TestFixtureKind",

		CanonicalName: "TestFixtureKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Policy::Schema::TestPackageKind",

		CanonicalName: "TestPackageKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Policy::Schema::TestCompileKind",

		CanonicalName: "TestCompileKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Policy::Schema::TestSuiteKind",

		CanonicalName: "TestSuiteKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Policy::Schema::TestCarryKind",

		CanonicalName: "TestCarryKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Policy::Schema::TestRunnerKind",

		CanonicalName: "TestRunnerKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Policy::Schema::ExcludeFamilyKind",

		CanonicalName: "ExcludeFamilyKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Prerequisite::ExtensionPoint::Contract::Found::Struct",

		CanonicalName: "ContractFoundRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Prerequisite::ExtensionPoint::Visit::Collector::Struct",

		CanonicalName: "VisitCollectorRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Reach::Explore::Topology::Graph::Struct",

		CanonicalName: "TopologyGraphRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Graph_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Reach::Support::Collector::Struct",

		CanonicalName: "SupportCollectorRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Realize::Context::Struct",

		CanonicalName: "RealizeContextRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Context_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Realize::Outcome::Enum",

		CanonicalName: "RealizeOutcomeEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Receipt::Receipt::Struct",

		CanonicalName: "ReceiptReceiptRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Replace::Literal::Outcome::Enum",

		CanonicalName: "LiteralOutcomeEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Replace::Literal::Rule::Struct",

		CanonicalName: "LiteralRuleRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Constraint_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Replace::Package::PackageRoot::Struct",

		CanonicalName: "PackagePackageRoot",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Rewrite::Ast::Method_Span::Finder",

		CanonicalName: "Finder",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Rewrite::Ast::Placeholder::Collector",

		CanonicalName: "Collector",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Rewrite::Ast::Placeholder::Literal",

		CanonicalName: "Literal",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Rewrite::Builtin::Scanner::BuiltinScanner",

		CanonicalName: "BuiltinScanner",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Rewrite::Contract::Outcome::Enum",

		CanonicalName: "ContractOutcomeEnumType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Rewrite::Contract::Placement::Struct",

		CanonicalName: "ContractPlacementRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Rewrite::Pass::Asset::Files::Finder",

		CanonicalName: "Finder",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Rewrite::Pass::Asset::Report::Struct",

		CanonicalName: "AssetReportRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Rewrite::Pass::Builtin::Result::Report::Struct",

		CanonicalName: "ResultReportRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Rewrite::Pass::ExtHostAPIBinding::Report::Struct",

		CanonicalName: "ExtHostAPIBindingReportRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Rewrite::Pass::Filesystem::Report",

		CanonicalName: "Report",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Rewrite::Pass::Filesystem::Finder",

		CanonicalName: "Finder",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Rewrite::Pass::Icon::Report::Struct",

		CanonicalName: "IconReportRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Rewrite::Pass::Search::Files::Finder",

		CanonicalName: "Finder",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Rewrite::Pass::Search::Report::Struct",

		CanonicalName: "SearchReportRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Rewrite::Pass::Static::Report::Struct",

		CanonicalName: "StaticReportRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Rewrite::Pass::Telemetry::Files::Collector",

		CanonicalName: "Collector",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Rewrite::Pass::Telemetry::Report::Struct",

		CanonicalName: "TelemetryReportRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Rewrite::Polyfill::FileProtocol::FileSystemRequest",

		CanonicalName: "FileSystemRequest",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Rewrite::Polyfill::FileProtocol::FileSystemResponse",

		CanonicalName: "FileSystemResponse",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Rewrite::Polyfill::FileProtocol::ProtocolHandler",

		CanonicalName: "ProtocolHandler",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Rewrite::Polyfill::IPCRenderer::IPCRendererEvent",

		CanonicalName: "IPCRendererEvent",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Rewrite::Polyfill::IPCRenderer::IPCRenderer",

		CanonicalName: "IPCRenderer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Rewrite::Polyfill::IPCRenderer::ReplyHandler",

		CanonicalName: "ReplyHandler",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Rewrite::Polyfill::IPCRenderer::SendToRequest",

		CanonicalName: "SendToRequest",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Rewrite::Polyfill::IPCRenderer::ChannelEventWire",

		CanonicalName: "ChannelEventWire",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Rewrite::Polyfill::IPCRenderer::IPCRendererImpl",

		CanonicalName: "IPCRendererImpl",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Rewrite::Polyfill::Process::Window",

		CanonicalName: "Window",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Rewrite::Polyfill::Process::ProcessVersions",

		CanonicalName: "ProcessVersions",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Rewrite::Polyfill::Process::ProcessCPUUsage",

		CanonicalName: "ProcessCPUUsage",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Rewrite::Polyfill::Process::ProcessMemoryInfo",

		CanonicalName: "ProcessMemoryInfo",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Rewrite::Polyfill::Process::ProcessEventType",

		CanonicalName: "ProcessEventType",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Rewrite::Polyfill::Process::ProcessEventListener",

		CanonicalName: "ProcessEventListener",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Rewrite::Polyfill::Process::ProcessConfig",

		CanonicalName: "ProcessConfiguration",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_FullWord",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Rewrite::Polyfill::Process::ProcessPolyfill",

		CanonicalName: "ProcessPolyfill",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Rewrite::Polyfill::Tauri::InvokeFn",

		CanonicalName: "InvokeFunction",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_FullWord",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Rewrite::Polyfill::Tauri::TauriEvent",

		CanonicalName: "TauriEvent",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Rewrite::Polyfill::Tauri::TauriInternals",

		CanonicalName: "TauriInternals",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Rewrite::Polyfill::Tauri::TauriGlobal",

		CanonicalName: "TauriGlobal",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Rewrite::Polyfill::Telemetry::PolyfillTelemetry",

		CanonicalName: "PolyfillTelemetry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Rewrite::Program::Payload::DisableLazyPaint::RAFEntry",

		CanonicalName: "RAFEntry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Rewrite::Program::Payload::DisableLazyPaint::FastIntersectionObserverInit",

		CanonicalName: "FastIntersectionObserverInit",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Rewrite::Program::Payload::DisableLazyPaint::FastIntersectionEntry",

		CanonicalName: "FastIntersectionEntry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Rewrite::Program::Payload::DisableLazyPaint::FastIntersectionObserver",

		CanonicalName: "FastIntersectionObserver",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Rewrite::Program::Payload::EagerIdleValue::SyntheticIdleDeadline",

		CanonicalName: "SyntheticIdleDeadline",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Rewrite::Program::Payload::EagerLifecyclePhase::ServicesAccessor",

		CanonicalName: "ServicesAccessor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Rewrite::Program::Payload::EagerLifecyclePhase::LifecycleService",

		CanonicalName: "LifecycleService",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Rewrite::Program::Payload::EagerLifecyclePhase::CelServices",

		CanonicalName: "CelServices",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Rewrite::Program::Payload::TelemetryConsentOff::PrebakeKey",

		CanonicalName: "PrebakeKey",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Rewrite::Program::Terminal::Body::TerminalBody",

		CanonicalName: "TerminalBody",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Rewrite::Resource::Loader::Collector::Struct",

		CanonicalName: "LoaderCollectorRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Rewrite::Resource::SecretStorage::Collector",

		CanonicalName: "Collector",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Rewrite::Resource::Worker::Workers::Struct",

		CanonicalName: "WorkerWorkers",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Rewrite::Shapes::Drag::Selectors::Struct",

		CanonicalName: "DragSelectors",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Rewrite::Shapes::Payload::Contract::Asset::Struct",

		CanonicalName: "ContractAssetRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Rewrite::Shapes::Payload::Contract::Entry::Struct",

		CanonicalName: "ContractEntryRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Rewrite::Shapes::Payload::Contract::Refusal::Struct",

		CanonicalName: "ContractRefusalRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Rewrite::Shapes::Payload::Contract::Report::Struct",

		CanonicalName: "ContractReportRowType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Rewrite::Shapes::Payload::Contract::Sheet::Struct",

		CanonicalName: "ContractSheet",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Rewrite::Shapes::Payload::Table::Payload_Table::Schema::PayloadTableKind",

		CanonicalName: "PayloadTableKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Rewrite::Shapes::Program::Contract::Effect::Enum",

		CanonicalName: "ContractEffectEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Rewrite::Shapes::Program::Contract::Find::Enum",

		CanonicalName: "ContractFind",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Rewrite::Shapes::Program::Contract::Outcome::Enum",

		CanonicalName: "ContractOutcomeEnumType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Rewrite::Shapes::Program::Contract::Place::Enum",

		CanonicalName: "ContractPlace",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Rewrite::Shapes::Program::Contract::Step::Struct",

		CanonicalName: "ContractStepRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Rewrite::Shapes::Program::Match::Matcher::Struct",

		CanonicalName: "MatchMatcher",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Rewrite::Shapes::Program::Render::Fill_Scripts::Finder",

		CanonicalName: "Finder",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Rewrite::Shapes::Terminal::Effect::Enum",

		CanonicalName: "TerminalEffectEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Rewrite::Shapes::Webview::Apply::Patch_Sandbox_Element::Finder",

		CanonicalName: "Finder",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Rewrite::Shapes::Webview::Contract::Effect::Enum",

		CanonicalName: "ContractEffectEnumType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Rewrite::Shapes::Webview::ServiceWorker::Patch_Service_Worker::Edit_Text",

		CanonicalName: "Edit_Text",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Rewrite::Shapes::Webview::ServiceWorker::Step::Enum",

		CanonicalName: "ServiceWorkerStepEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Schema::API::Struct",

		CanonicalName: "SchemaAPI",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Schema::Collect::Interface_Collector::Struct",

		CanonicalName: "CollectInterface_Collector",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Schema::Collect::Languages_Collector::Struct",

		CanonicalName: "CollectLanguages_Collector",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Schema::Fixture::Build::Type_References::Struct",

		CanonicalName: "BuildType_References",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Schema::Inventory::Dts::Struct",

		CanonicalName: "InventoryDts",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Schema::Inventory::Parse::Proxy_Collector::Struct",

		CanonicalName: "ParseProxy_Collector",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Schema::Inventory::Protocol::Struct",

		CanonicalName: "InventoryProtocol",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Schema::Protocol::Parse::Protocol_Collector::Struct",

		CanonicalName: "ParseProtocol_Collector",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Schema::Protocol::Shape::Channel::Struct",

		CanonicalName: "ShapeChannelRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Channel_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Schema::Protocol::Shape::Host_Method::Struct",

		CanonicalName: "ShapeHost_Method",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Schema::Protocol::Shape::Param_Signature::Struct",

		CanonicalName: "ShapeParam_Signature",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Property_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Schema::Protocol::Shape::Shape::Struct",

		CanonicalName: "ShapeShapeRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Schema::Protocol::Struct",

		CanonicalName: "SchemaProtocolRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Schema::Shape::API_Param::Struct",

		CanonicalName: "ShapeAPI_Param",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Field_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Schema::Shape::Field::Struct",

		CanonicalName: "ShapeField",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Field_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Schema::Shape::Interface::Struct",

		CanonicalName: "ShapeInterface",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Schema::Shape::Method::Struct",

		CanonicalName: "ShapeMethod",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Schema::Shape::Method_Param::Struct",

		CanonicalName: "ShapeMethod_Param",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Field_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Schema::Shape::Model::Struct",

		CanonicalName: "ShapeModelRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Schema::Types::Struct",

		CanonicalName: "SchemaTypes",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Schema::Unified::Struct",

		CanonicalName: "SchemaUnified",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Sequential::Outcome::Enum",

		CanonicalName: "SequentialOutcomeEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Sequential::Selection::Struct",

		CanonicalName: "SequentialSelectionRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Server::Product::Resolved::Struct",

		CanonicalName: "ProductResolvedRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Server::Product::Struct",

		CanonicalName: "ServerProduct",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Server::Stylesheet::Prefixer::Struct",

		CanonicalName: "StylesheetPrefixer",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::StaticBlock::Outcome::Enum",

		CanonicalName: "StaticBlockOutcomeEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::StaticBlock::Refs::Struct",

		CanonicalName: "StaticBlockRefs",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Relation_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Style::Compile::Struct::Struct",

		CanonicalName: "StyleCompileRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Substitute::Contract::Schema::SubstitutionKind",

		CanonicalName: "SubstitutionKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Substitute::Infer::Gap::Struct",

		CanonicalName: "InferGap",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Placeholder_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Substitute::Infer::Resolution::Enum",

		CanonicalName: "InferResolution",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Substitute::Infer::Surface::Struct",

		CanonicalName: "InferSurface",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Substitute::Install::Contract::Outcome::Enum",

		CanonicalName: "ContractOutcomeEnumType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Substitute::Install::Contract::Report::Struct",

		CanonicalName: "ContractReportRowType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Substitute::Select::Selection::Enum",

		CanonicalName: "SelectSelectionEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Substitute::Type::ExportBinding::Struct",

		CanonicalName: "TypeExportBinding",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Link_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Substitute::Type::Materialization::Enum",

		CanonicalName: "TypeMaterialization",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Substitute::Type::Substitution::Struct",

		CanonicalName: "TypeSubstitution",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Substitute::Type::Surface::Enum",

		CanonicalName: "TypeSurfaceEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Test::Build::Artifact::Module_Row",

		CanonicalName: "Module_Row",

		NewPath: None,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Test::Build::Artifact::Fixture_Row",

		CanonicalName: "Fixture_Row",

		NewPath: None,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Test::Build::Artifact::Harness_Row",

		CanonicalName: "Harness_Row",

		NewPath: None,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Test::Build::Artifact::Assembled",

		CanonicalName: "Assembled",

		NewPath: None,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Test::Build::Artifact::Written",

		CanonicalName: "Written",

		NewPath: None,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Test::Build::Artifact::stripping",

		CanonicalName: "stripping",

		NewPath: None,

		Classification: "Test_Reviewed_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Test::Build::Cache::Compiled",

		CanonicalName: "Compiled",

		NewPath: None,

		Classification: "Test_Reviewed_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Test::Build::Check::Report",

		CanonicalName: "Report",

		NewPath: None,

		Classification: "Test_Reviewed_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Test::Build::Compile::Compiled",

		CanonicalName: "Compiled",

		NewPath: None,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Test::Build::Compile::Report",

		CanonicalName: "Report",

		NewPath: None,

		Classification: "Test_Reviewed_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Test::Build::Extension::Compile",

		CanonicalName: "Compile",

		NewPath: None,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Test::Build::Extension::Suite",

		CanonicalName: "Suite",

		NewPath: None,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Test::Build::Extension::Carry",

		CanonicalName: "Carry",

		NewPath: None,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Test::Build::Extension::Plan_Entry",

		CanonicalName: "Plan_Entry",

		NewPath: None,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Test::Build::Extension::Module_Row",

		CanonicalName: "Module_Row",

		NewPath: None,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Test::Build::Extension::File_Row",

		CanonicalName: "File_Row",

		NewPath: None,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Test::Build::Extension::Report",

		CanonicalName: "Report",

		NewPath: None,

		Classification: "Test_Reviewed_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Test::Build::Extension::Esm_Detector",

		CanonicalName: "Esm_Detector",

		NewPath: None,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Test::Build::Plan::Entry",

		CanonicalName: "Entry",

		NewPath: None,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Test::Build::Plan::Plan",

		CanonicalName: "Plan",

		NewPath: None,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Test::Build::Summary::Summary",

		CanonicalName: "Summary",

		NewPath: None,

		Classification: "Test_Reviewed_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Test::Stage::Classify::Host",

		CanonicalName: "Host",

		NewPath: None,

		Classification: "Test_Reviewed_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Test::Stage::Classify::Requirements",

		CanonicalName: "Requirements",

		NewPath: None,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Test::Stage::Classify::Struct",

		CanonicalName: "StageClassify",

		NewPath: None,

		Classification: "Test_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Test::Stage::Classify::Specifier_Collector",

		CanonicalName: "Specifier_Collector",

		NewPath: None,

		Classification: "Test_Reviewed_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Test::Stage::Compile::Compiled",

		CanonicalName: "Compiled",

		NewPath: None,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Test::Stage::Compile::Report",

		CanonicalName: "Report",

		NewPath: None,

		Classification: "Test_Reviewed_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Test::Stage::Manifest::Build_Info",

		CanonicalName: "Build_Info",

		NewPath: None,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Test::Stage::Runtime::Fixture",

		CanonicalName: "Fixture",

		NewPath: None,

		Classification: "Test_Reviewed_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Test::Stage::Runtime::Package",

		CanonicalName: "Package",

		NewPath: None,

		Classification: "Test_Reviewed_Group",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Test::Stage::Runtime::Package_Status",

		CanonicalName: "Package_Status",

		NewPath: None,

		Classification: "Test_Reviewed_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Test::Stage::Runtime::Report",

		CanonicalName: "Report",

		NewPath: None,

		Classification: "Test_Reviewed_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Test::Stage::Runtime::Planned_Package",

		CanonicalName: "Planned_Package",

		NewPath: None,

		Classification: "Test_Reviewed_Group",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Worker::Info::Struct",

		CanonicalName: "WorkerInfo",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Worker::Kind::Enum",

		CanonicalName: "WorkerKindEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Test::Accounts::github-auth-activation.selftest::FakeURIEventHandler",

		CanonicalName: "FakeURIEventHandler",

		NewPath: None,

		Classification: "Test_Reviewed_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Test::Accounts::github-auth-activation.selftest::FakeGitHubSessionEngine",

		CanonicalName: "FakeGitHubSessionEngine",

		NewPath: None,

		Classification: "Test_Reviewed_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Test::Accounts::github-auth-activation.selftest::FakeGitHubEnterpriseAuthenticationProvider",

		CanonicalName: "FakeGitHubEnterpriseAuthenticationProvider",

		NewPath: None,

		Classification: "Test_Reviewed_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Test::Boot::boot-rejection-sources.selftest::Service",

		CanonicalName: "Service",

		NewPath: None,

		Classification: "Test_Reviewed_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Test::FactScanCache::Precedence::NeverCombine",

		CanonicalName: "NeverCombine",

		NewPath: None,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Test::FactScanCache::Support::Scratch",

		CanonicalName: "Scratch",

		NewPath: None,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Test::Helper::Service::Service",

		CanonicalName: "Service",

		NewPath: None,

		Classification: "Test_Reviewed_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Test::Modules::WorkingDirectory",

		CanonicalName: "WorkingDirectory",

		NewPath: None,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Test::Rewrite::Pass::TelemetryAppender.selftest::GetterOnlyClient",

		CanonicalName: "GetterOnlyClient",

		NewPath: None,

		Classification: "Test_Reviewed_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Test::Rewrite::Pass::TelemetryAppender.selftest::SetterClient",

		CanonicalName: "SetterClient",

		NewPath: None,

		Classification: "Test_Reviewed_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Test::Rewrite::Pass::TelemetryAppender.selftest::ThrowingSetterClient",

		CanonicalName: "ThrowingSetterClient",

		NewPath: None,

		Classification: "Test_Reviewed_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Test::Rewrite::Pass::TelemetryAppender.selftest::ThrowingTrackClient",

		CanonicalName: "ThrowingTrackClient",

		NewPath: None,

		Classification: "Test_Reviewed_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Test::Server::Support::Fixture::Struct",

		CanonicalName: "SupportFixtureRow",

		NewPath: None,

		Classification: "Test_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Test::Upstream::Automate::UsageError",

		CanonicalName: "UsageError",

		NewPath: None,

		Classification: "Test_Reviewed_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Test::Upstream::ElectronOracle::OracleError",

		CanonicalName: "OracleError",

		NewPath: None,

		Classification: "Test_Reviewed_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Schema::Collect::Target_Collector::Struct",

		CanonicalName: "Struct",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
];
