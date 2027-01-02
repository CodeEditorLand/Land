//! # Carrier::Ontology::Migration::Manifest::Mountain: Element/Mountain declaration shard
//!
//! ## Contract
//!
//! - Static authored migration rows for first-party type declarations owned by
//!   Element/Mountain.
//! - Rows are typed `CuratedEntry` values referencing classification groups
//!   in `Classification::GROUPS`.
//!
//! ## Limits
//!
//! - Data only; registry/validation live in Registry/Validation.
use super::super::CuratedEntry;

pub static CURATED: &[CuratedEntry::Struct] = &[
	CuratedEntry::Struct {
		ID: "Composition::Fact::Agent::Fn::Row",

		CanonicalName: "Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composition::Model::Cache::Tests::Temp",

		CanonicalName: "Temp",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composition::Pipeline::Run::Trace",

		CanonicalName: "Trace",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composition::Registry::SettleRegistries::Reactor::Tests::Temp",

		CanonicalName: "Temp",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composition::Registry::SettleRegistries::Reactor::Place",

		CanonicalName: "Place",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composition::Registry::SettleRegistries::Reactor::Slot",

		CanonicalName: "Slot",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Slot",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composition::Registry::SettleRegistries::Reactor::Output",

		CanonicalName: "Output",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composition::Registry::SettleRegistries::Reactor::Record",

		CanonicalName: "Record",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composition::Registry::SettleRegistries::Reactor::Context",

		CanonicalName: "Context",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Context",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composition::Registry::SettleRegistries::Reactor::Delta",

		CanonicalName: "Delta",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composition::Tauri::Asset_Plan::File",

		CanonicalName: "File",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composition::Tauri::Asset_Plan::Plan",

		CanonicalName: "Plan",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composition::Tauri::Asset_Plan::Skip",

		CanonicalName: "Skip",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composition::Tauri::Asset_Plan::Ready",

		CanonicalName: "Ready",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composition::Tauri::Asset_Plan::Copy_Outcome",

		CanonicalName: "Copy_Outcome",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composition::Tauri::Asset_Proactor::Mode",

		CanonicalName: "Mode",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composition::Tauri::Asset_Proactor::Lane",

		CanonicalName: "Lane",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composition::Tauri::Asset_Proactor::Phase",

		CanonicalName: "Phase",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composition::Tauri::Asset_Proactor::Record_Kind",

		CanonicalName: "Record_Kind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composition::Tauri::Asset_Proactor::File_Outcome_Kind",

		CanonicalName: "File_Outcome_Kind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composition::Tauri::Asset_Proactor::File_Record",

		CanonicalName: "File_Record",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composition::Tauri::Asset_Proactor::Report",

		CanonicalName: "Report",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composition::Tauri::Asset_Proactor::Failure",

		CanonicalName: "Failure",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composition::Tauri::Asset_Proactor::Record",

		CanonicalName: "Record",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composition::Tauri::Asset_Proactor::Job_Record",

		CanonicalName: "Job_Record",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composition::Tauri::Asset_Proactor::Options",

		CanonicalName: "Options",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composition::Tauri::Asset_Proactor::Counters",

		CanonicalName: "Counters",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composition::Tauri::Asset_Proactor::Job_View",

		CanonicalName: "Job_View",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composition::Tauri::Asset_Proactor::Snapshot",

		CanonicalName: "Snapshot",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composition::Tauri::Asset_Proactor::Event",

		CanonicalName: "Event",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composition::Tauri::Asset_Proactor::Command",

		CanonicalName: "Command",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composition::Tauri::Asset_Proactor::Task_Result",

		CanonicalName: "Task_Result",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composition::Tauri::Asset_Proactor::Flight_Kind",

		CanonicalName: "Flight_Kind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composition::Tauri::Asset_Proactor::Flight",

		CanonicalName: "Flight",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composition::Tauri::Asset_Proactor::Job",

		CanonicalName: "Job",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composition::Tauri::Asset_Proactor::Start_Reply",

		CanonicalName: "Start_Reply",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composition::Tauri::Asset_Proactor::Forward",

		CanonicalName: "Forward",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composition::Tauri::Asset_Proactor::Owner",

		CanonicalName: "Owner",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composition::Tauri::Asset_Proactor::Handle",

		CanonicalName: "Handle",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composition::Tauri::Asset_Proactor::Handle_Inner",

		CanonicalName: "Handle_Inner",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Composition::Tauri::Embedded_Assets::Summary",

		CanonicalName: "Summary",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Configuration::Build::Discover::Found",

		CanonicalName: "Found",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Configuration::Build::Discover::Tree",

		CanonicalName: "Tree",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Configuration::Build::Reactor::Manifest::Entry",

		CanonicalName: "Entry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Configuration::Build::Reactor::Unit",

		CanonicalName: "Unit",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::DTO::Document::CustomDocumentStateDTO::Struct",

		CanonicalName: "DocumentCustomDocumentStateDTO",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::DTO::Document::DocumentStateDTO::ApplyOutcome::Enum",

		CanonicalName: "DocumentStateDTOApplyOutcome",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::DTO::Document::DocumentStateDTO::Struct",

		CanonicalName: "DocumentDocumentStateDTO",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::DTO::Document::RPCModelContentChangeDTO::Struct",

		CanonicalName: "DocumentRPCModelContentChangeDTORowType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::DTO::Document::RPCRangeDTO::Struct",

		CanonicalName: "DocumentRPCRangeDTORowType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::Struct",

		CanonicalName: "ExtensionExtensionDescriptionStateDTO",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::DTO::Extension::ProviderRegistrationDTO::Struct",

		CanonicalName: "ExtensionProviderRegistrationDTO",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::DTO::Surface::OutputChannelStateDTO::Struct",

		CanonicalName: "SurfaceOutputChannelStateDTO",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::DTO::Surface::TerminalStateDTO::ProcessKillerHandle::Type",

		CanonicalName: "TerminalStateDTOProcessKillerHandle",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Property_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::DTO::Surface::TerminalStateDTO::PTYMasterHandle::Type",

		CanonicalName: "TerminalStateDTOPTYMasterHandle",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Property_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::DTO::Surface::TerminalStateDTO::Struct",

		CanonicalName: "SurfaceTerminalStateDTO",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::DTO::Surface::TreeViewStateDTO::Struct",

		CanonicalName: "SurfaceTreeViewStateDTO",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::DTO::Surface::WebviewStateDTO::Struct",

		CanonicalName: "SurfaceWebviewStateDTO",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::DTO::Surface::WindowStateDTO::Struct",

		CanonicalName: "SurfaceWindowStateDTORowType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::DTO::Workspace::MergedConfigurationStateDTO::Struct",

		CanonicalName: "WorkspaceMergedConfigurationStateDTO",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::Struct",

		CanonicalName: "WorkspaceWorkSpaceFolderStateDTORowType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::Internal::ExtensionScanner::LoadFromCache::CacheBlob::Struct",

		CanonicalName: "LoadFromCacheCacheBlob",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::Internal::ExtensionScanner::LoadFromCache::CachedEntry::Struct",

		CanonicalName: "LoadFromCacheCachedEntry",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::ApplicationState::SharedApplicationState::Type",

		CanonicalName: "ApplicationStateSharedApplicationState",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::ApplicationState::Struct",

		CanonicalName: "StateApplicationState",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::ConfigurationState::MementoChange::Event::Struct",

		CanonicalName: "MementoChangeEventRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::ConfigurationState::MementoChange::FlushHook::Type",

		CanonicalName: "MementoChangeFlushHook",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::ConfigurationState::MementoChange::Kind::Enum",

		CanonicalName: "MementoChangeKindEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::ConfigurationState::MementoChange::Registry::ValueCallback",

		CanonicalName: "ValueCallback",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::ConfigurationState::MementoChange::Registry::TargetCallback",

		CanonicalName: "TargetCallback",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::ConfigurationState::MementoChange::Registry::ValueListener",

		CanonicalName: "ValueListener",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::ConfigurationState::MementoChange::Registry::TargetListener",

		CanonicalName: "TargetListener",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::ConfigurationState::MementoChange::Registry::Struct",

		CanonicalName: "MementoChangeRegistryRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Registry_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::ConfigurationState::MementoChange::Scope::Enum",

		CanonicalName: "MementoChangeScopeEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::ConfigurationState::MementoChange::Subscription::Struct",

		CanonicalName: "MementoChangeSubscription",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Channel_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::ConfigurationState::Reactor::Command::Command",

		CanonicalName: "Command",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::ConfigurationState::Reactor::ConfigurationReactor::ConfigurationReactor",

		CanonicalName: "ConfigurationReactor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::ConfigurationState::Reactor::Handle::Handle",

		CanonicalName: "Handle",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::ConfigurationState::ReactorMemento::Command::Command",

		CanonicalName: "Command",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::ConfigurationState::ReactorMemento::Handle::Handle",

		CanonicalName: "Handle",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::ConfigurationState::ReactorMemento::MementoReactor::MementoReactor",

		CanonicalName: "MementoReactor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::ConfigurationState::ReactorMemento::Snapshot::Type",

		CanonicalName: "ReactorMementoSnapshotType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Collection_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::ConfigurationState::ReactorMemento::Test::SetGetValueClearReplaceParity::Reference",

		CanonicalName: "Reference",

		NewPath: None,

		Classification: "Test_Reviewed_Relation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::ConfigurationState::Struct",

		CanonicalName: "StateConfigurationState",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::ExtensionState::ExtensionRegistry::Reactor::CommandRegistryCommand::CommandRegistryCommand",

		CanonicalName: "CommandRegistryCommand",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::ExtensionState::ExtensionRegistry::Reactor::CommandRegistryHandle::CommandRegistryHandle",

		CanonicalName: "CommandRegistryHandle",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::ExtensionState::ExtensionRegistry::Reactor::CommandRegistryReactor::CommandRegistryReactor",

		CanonicalName: "CommandRegistryReactor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::ExtensionState::ExtensionRegistry::Reactor::RegistrySnapshot::RegistrySnapshot",

		CanonicalName: "RegistrySnapshot",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::ExtensionState::ExtensionRegistry::Reactor::StateCommand::StateCommand",

		CanonicalName: "StateCommand",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::ExtensionState::ExtensionRegistry::Reactor::StateHandle::StateHandle",

		CanonicalName: "StateHandle",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::ExtensionState::ExtensionRegistry::Reactor::StateReactor::StateReactor",

		CanonicalName: "StateReactor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::ExtensionState::ExtensionRegistry::Struct",

		CanonicalName: "ExtensionStateExtensionRegistryRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Registry_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::ExtensionState::ExtensionRegistry::Struct#2",

		CanonicalName: "ExtensionStateExtensionRegistryRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Registry_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::ExtensionState::ProviderRegistration::Reactor::Command::Command",

		CanonicalName: "Command",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::ExtensionState::ProviderRegistration::Reactor::Handle::Handle",

		CanonicalName: "Handle",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::ExtensionState::ProviderRegistration::Reactor::ProviderRegistrationReactor::ProviderRegistrationReactor",

		CanonicalName: "ProviderRegistrationReactor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::ExtensionState::ProviderRegistration::Reactor::Snapshot::Type",

		CanonicalName: "ReactorSnapshotTypeType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::ExtensionState::ProviderRegistration::Struct",

		CanonicalName: "ExtensionStateProviderRegistrationRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::ExtensionState::ProviderRegistration::Struct#2",

		CanonicalName: "ExtensionStateProviderRegistrationRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::ExtensionState::ScannedExtensions::Reactor::Command::Command",

		CanonicalName: "Command",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::ExtensionState::ScannedExtensions::Reactor::Handle::Handle",

		CanonicalName: "Handle",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::ExtensionState::ScannedExtensions::Reactor::ScannedExtensionsReactor::ScannedExtensionsReactor",

		CanonicalName: "ScannedExtensionsReactor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::ExtensionState::ScannedExtensions::Reactor::Snapshot::Type",

		CanonicalName: "ReactorSnapshotTypeType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Collection_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::ExtensionState::ScannedExtensions::Struct",

		CanonicalName: "ExtensionStateScannedExtensionsRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::ExtensionState::ScannedExtensions::Struct#2",

		CanonicalName: "ExtensionStateScannedExtensionsRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::ExtensionState::State::Struct",

		CanonicalName: "ExtensionStateStateRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Diagnostics::Diagnostics::Reactor::Command::Command",

		CanonicalName: "Command",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Diagnostics::Diagnostics::Reactor::DiagnosticsReactor::DiagnosticsReactor",

		CanonicalName: "DiagnosticsReactor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Diagnostics::Diagnostics::Reactor::Handle::Handle",

		CanonicalName: "Handle",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Diagnostics::Diagnostics::Reactor::Snapshot::Type",

		CanonicalName: "ReactorSnapshotTypeType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Collection_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Diagnostics::Diagnostics::Struct",

		CanonicalName: "DiagnosticsDiagnostics",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Diagnostics::Markers::Reactor::Command::Command",

		CanonicalName: "Command",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Diagnostics::Markers::Reactor::Handle::Handle",

		CanonicalName: "Handle",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Diagnostics::Markers::Reactor::MarkersReactor::MarkersReactor",

		CanonicalName: "MarkersReactor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Diagnostics::Markers::Reactor::Snapshot::Snapshot",

		CanonicalName: "Snapshot",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Diagnostics::Markers::Struct",

		CanonicalName: "DiagnosticsMarkers",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::Decorations::DecorationData::Struct",

		CanonicalName: "DecorationsDecorationDataRowType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::Decorations::DecorationsState::Reactor::EntryCommand::Command",

		CanonicalName: "Command",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::Decorations::DecorationsState::Reactor::EntryHandle::Handle",

		CanonicalName: "Handle",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::Decorations::DecorationsState::Reactor::EntryReactor::EntryReactor",

		CanonicalName: "EntryReactor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::Decorations::DecorationsState::Reactor::EntrySnapshot::Type",

		CanonicalName: "ReactorEntrySnapshot",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Collection_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::Decorations::DecorationsState::Reactor::TypeKeyCommand::Command",

		CanonicalName: "Command",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::Decorations::DecorationsState::Reactor::TypeKeyHandle::Handle",

		CanonicalName: "Handle",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::Decorations::DecorationsState::Reactor::TypeKeyReactor::TypeKeyReactor",

		CanonicalName: "TypeKeyReactor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::Decorations::DecorationsState::Reactor::TypeKeySnapshot::Type",

		CanonicalName: "ReactorTypeKeySnapshot",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::Decorations::DecorationsState::Struct",

		CanonicalName: "DecorationsDecorationsState",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::Documents::Reactor::Command::Command",

		CanonicalName: "Command",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::Documents::Reactor::DocumentReactor::DocumentReactor",

		CanonicalName: "DocumentReactor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::Documents::Reactor::Handle::Handle",

		CanonicalName: "Handle",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::Documents::Struct",

		CanonicalName: "EditorDocuments",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::Keybindings::KeybindingEntry::Struct",

		CanonicalName: "KeybindingsKeybindingEntry",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::Keybindings::Keybindings::Struct",

		CanonicalName: "KeybindingsKeybindings",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::Keybindings::KeybindingState::Struct",

		CanonicalName: "KeybindingsKeybindingStateRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::Keybindings::KeybindingState::Struct#2",

		CanonicalName: "KeybindingsKeybindingStateRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::Keybindings::Reactor::Command::Command",

		CanonicalName: "Command",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::Keybindings::Reactor::Handle::Handle",

		CanonicalName: "Handle",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::Keybindings::Reactor::KeybindingsReactor::KeybindingsReactor",

		CanonicalName: "KeybindingsReactor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::Keybindings::Reactor::Snapshot::Struct",

		CanonicalName: "ReactorSnapshotRowType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::Keybindings::ResolvedKeybindingCache::Struct",

		CanonicalName: "KeybindingsResolvedKeybindingCache",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Storage_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::Keybindings::ResolvedKeybindingStamp::Struct",

		CanonicalName: "KeybindingsResolvedKeybindingStamp",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::NavigationHistory::History::Struct",

		CanonicalName: "NavigationHistoryHistory",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::NavigationHistory::NavigationHistoryState::Struct",

		CanonicalName: "NavigationHistoryNavigationHistoryStateRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::NavigationHistory::NavigationHistoryState::Struct#2",

		CanonicalName: "NavigationHistoryNavigationHistoryStateRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::NavigationHistory::Reactor::Command::Command",

		CanonicalName: "Command",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::NavigationHistory::Reactor::Handle::Handle",

		CanonicalName: "Handle",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::NavigationHistory::Reactor::NavigationHistoryReactor::NavigationHistoryReactor",

		CanonicalName: "NavigationHistoryReactor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::NavigationHistory::Reactor::Snapshot::Struct",

		CanonicalName: "ReactorSnapshotRowType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::WorkingCopy::Reactor::Command::Command",

		CanonicalName: "Command",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::WorkingCopy::Reactor::Handle::Handle",

		CanonicalName: "Handle",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::WorkingCopy::Reactor::WorkingCopyReactor::WorkingCopyReactor",

		CanonicalName: "WorkingCopyReactor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::WorkingCopy::Struct",

		CanonicalName: "EditorWorkingCopy",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::ExtensionMetadata::Reactor::Command::Command",

		CanonicalName: "Command",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::ExtensionMetadata::Reactor::ExtensionMetadataReactor::ExtensionMetadataReactor",

		CanonicalName: "ExtensionMetadataReactor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::ExtensionMetadata::Reactor::Handle::Handle",

		CanonicalName: "Handle",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::ExtensionMetadata::Reactor::Snapshot::Type",

		CanonicalName: "ReactorSnapshotTypeType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Collection_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::ExtensionMetadata::Reactor::Test::MergeReplaceRemoveClearParity::Reference",

		CanonicalName: "Reference",

		NewPath: None,

		Classification: "Test_Reviewed_Relation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::Debug::BreakpointEntry::Struct",

		CanonicalName: "DebugBreakpointEntryRowType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugAdapterDescriptorFactoryRegistration::Struct",

		CanonicalName: "DebugDebugAdapterDescriptorFactoryRegistration",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugConfigurationProviderRegistration::Struct",

		CanonicalName: "DebugDebugConfigurationProviderRegistration",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugSessionEntry::Struct",

		CanonicalName: "DebugDebugSessionEntry",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::Struct",

		CanonicalName: "DebugDebugStateRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::Struct#2",

		CanonicalName: "DebugDebugStateRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::Debug::Reactor::PendingCommand::PendingCommand",

		CanonicalName: "PendingCommand",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::Debug::Reactor::PendingHandle::Handle",

		CanonicalName: "Handle",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::Debug::Reactor::PendingReactor::PendingReactor",

		CanonicalName: "PendingReactor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::Debug::Reactor::PendingSnapshot::PendingSnapshot",

		CanonicalName: "PendingSnapshot",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::Debug::Reactor::RegistryCommand::RegistryCommand",

		CanonicalName: "RegistryCommand",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::Debug::Reactor::RegistryHandle::Handle",

		CanonicalName: "Handle",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::Debug::Reactor::RegistryReactor::RegistryReactor",

		CanonicalName: "RegistryReactor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::Debug::Reactor::RegistrySnapshot::RegistrySnapshot",

		CanonicalName: "RegistrySnapshot",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::Debug::Reactor::SessionCommand::SessionCommand",

		CanonicalName: "SessionCommand",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::Debug::Reactor::SessionHandle::Handle",

		CanonicalName: "Handle",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::Debug::Reactor::SessionReactor::SessionReactor",

		CanonicalName: "SessionReactor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::Debug::Reactor::SessionSnapshot::SessionSnapshot",

		CanonicalName: "SessionSnapshot",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::LifecyclePhase::Phase::Type",

		CanonicalName: "LifecyclePhasePhaseType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::LifecyclePhase::Reactor::Command::Command",

		CanonicalName: "Command",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::LifecyclePhase::Reactor::Handle::Handle",

		CanonicalName: "Handle",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::LifecyclePhase::Reactor::LifecycleReactor::LifecycleReactor",

		CanonicalName: "LifecycleReactor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::LifecyclePhase::Reactor::Snapshot::Snapshot",

		CanonicalName: "Snapshot",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::LifecyclePhase::Reactor::Transition::Transition",

		CanonicalName: "Transition",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::LifecyclePhase::Struct",

		CanonicalName: "RuntimeLifecyclePhaseRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::LifecyclePhase::Struct#2",

		CanonicalName: "RuntimeLifecyclePhaseRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::IDCounter::Struct",

		CanonicalName: "CoreIDCounterRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::IDCounter::Struct#2",

		CanonicalName: "CoreIDCounterRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::IDCounter::Legacy",

		CanonicalName: "Legacy",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Reactor::Command::Change",

		CanonicalName: "Change",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Reactor::Command::EntryChange",

		CanonicalName: "EntryChange",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Reactor::Command::Command",

		CanonicalName: "Command",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Reactor::Handle::Handle",

		CanonicalName: "Handle",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Reactor::IDCounterCommand::Command",

		CanonicalName: "Command",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Reactor::IDCounterHandle::Handle",

		CanonicalName: "Handle",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Reactor::IDCounterReactor::IDCounterReactor",

		CanonicalName: "IDCounterReactor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Reactor::RegistryReactor::RegistryReactor",

		CanonicalName: "RegistryReactor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Reactor::Snapshot::Type",

		CanonicalName: "ReactorSnapshotTypeType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Registry::Struct",

		CanonicalName: "CoreRegistryRowType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Registry_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Registry::Struct#2",

		CanonicalName: "CoreRegistryRowType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Registry_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Registry::Legacy",

		CanonicalName: "Legacy",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::State::Struct",

		CanonicalName: "CoreStateRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::SharedRegistry",

		CanonicalName: "SharedRegistry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::SharedRegistry#2",

		CanonicalName: "SharedRegistry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::SharedIDCounter",

		CanonicalName: "SharedIDCounter",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::SharedIDCounter#2",

		CanonicalName: "SharedIDCounter",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::ChatState::Struct",

		CanonicalName: "FeaturesChatState",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::EditorState::Struct",

		CanonicalName: "FeaturesEditorState",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::LanguageModelState::Struct",

		CanonicalName: "FeaturesLanguageModelState",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::NotebookState::Struct",

		CanonicalName: "FeaturesNotebookState",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::ServiceState::Struct",

		CanonicalName: "FeaturesServiceState",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Testing::TestingState::Struct",

		CanonicalName: "TestingTestingState",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::Tasks::Reactor::Command::Command",

		CanonicalName: "Command",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::Tasks::Reactor::TasksHandle::TasksHandle",

		CanonicalName: "TasksHandle",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::Tasks::Reactor::TasksReactor::TasksReactor",

		CanonicalName: "TasksReactor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::Tasks::Reactor::TasksSnapshot::TasksSnapshot",

		CanonicalName: "TasksSnapshot",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::Tasks::Struct",

		CanonicalName: "RuntimeTasksRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::Tasks::Struct#2",

		CanonicalName: "RuntimeTasksRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::State::ExternalURIOpenerRegistration::Struct",

		CanonicalName: "StateExternalURIOpenerRegistration",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::State::ExternalURIOpenersReactor::Command::Command",

		CanonicalName: "Command",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::State::ExternalURIOpenersReactor::Handle::Handle",

		CanonicalName: "Handle",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::State::ExternalURIOpenersReactor::Reactor::ExternalURIOpenersReactor",

		CanonicalName: "ExternalURIOpenersReactor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::State::ExternalURIOpenersReactor::Snapshot::Snapshot",

		CanonicalName: "Snapshot",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::State::LanguageProviderCancellations::Command::Command",

		CanonicalName: "Command",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::State::LanguageProviderCancellations::Handle::Handle",

		CanonicalName: "Handle",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::State::LanguageProviderCancellations::Reactor::LanguageProviderCancellationsReactor",

		CanonicalName: "LanguageProviderCancellationsReactor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::State::LanguageProviderCancellations::Snapshot::Snapshot",

		CanonicalName: "Snapshot",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::State::SearchReactor::CancelOutcome::CancelOutcome",

		CanonicalName: "CancelOutcome",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::State::SearchReactor::Command::Command",

		CanonicalName: "Command",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::State::SearchReactor::Handle::Handle",

		CanonicalName: "Handle",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::State::SearchReactor::Reactor::SearchReactor",

		CanonicalName: "SearchReactor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::State::SearchReactor::Snapshot::Snapshot",

		CanonicalName: "Snapshot",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::State::Struct",

		CanonicalName: "FeatureStateStateRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Surface::OutputChannels::Reactor::Command::Command",

		CanonicalName: "Command",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Surface::OutputChannels::Reactor::Handle::Handle",

		CanonicalName: "Handle",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Surface::OutputChannels::Reactor::OutputChannelsReactor::OutputChannelsReactor",

		CanonicalName: "OutputChannelsReactor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Surface::OutputChannels::Reactor::Snapshot::Type",

		CanonicalName: "ReactorSnapshotTypeType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Surface::OutputChannels::Struct",

		CanonicalName: "SurfaceOutputChannels",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Surface::Terminals::AutoReplyRule::Struct",

		CanonicalName: "TerminalsAutoReplyRule",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Constraint_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Surface::Terminals::Terminals::Struct",

		CanonicalName: "TerminalsTerminals",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::Reactor::Command::Command",

		CanonicalName: "Command",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::Reactor::Handle::Handle",

		CanonicalName: "Handle",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::Reactor::Snapshot::Struct",

		CanonicalName: "ReactorSnapshotRowType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::Reactor::StartOutcome::Struct",

		CanonicalName: "ReactorStartOutcome",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::Reactor::TerminalRegistryReactor::TerminalRegistryReactor",

		CanonicalName: "TerminalRegistryReactor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::Struct",

		CanonicalName: "TerminalsTerminalState",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Surface::TreeViews::Reactor::Command::Command",

		CanonicalName: "Command",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Surface::TreeViews::Reactor::Handle::Handle",

		CanonicalName: "Handle",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Surface::TreeViews::Reactor::Snapshot::Type",

		CanonicalName: "ReactorSnapshotTypeType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Surface::TreeViews::Reactor::TreeViewsReactor::TreeViewsReactor",

		CanonicalName: "TreeViewsReactor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Surface::TreeViews::Struct",

		CanonicalName: "SurfaceTreeViews",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewPerformance::Struct",

		CanonicalName: "WebviewsWebviewPerformance",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewProviderRegistration::Struct",

		CanonicalName: "WebviewsWebviewProviderRegistration",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewRuntime::Struct",

		CanonicalName: "WebviewsWebviewRuntime",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::Reactor::Command::Command",

		CanonicalName: "Command",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::Reactor::Handle::Handle",

		CanonicalName: "Handle",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::Reactor::Snapshot::Struct",

		CanonicalName: "ReactorSnapshotRowType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::Reactor::WebviewsReactor::WebviewsReactor",

		CanonicalName: "WebviewsReactor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::Struct",

		CanonicalName: "WebviewsWebviewState",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::TestProviderState::Reactor::Command::Command",

		CanonicalName: "Command",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::TestProviderState::Reactor::Handle::Handle",

		CanonicalName: "Handle",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::TestProviderState::Reactor::Snapshot::Snapshot",

		CanonicalName: "Snapshot",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::TestProviderState::Reactor::TestProviderReactor::TestProviderReactor",

		CanonicalName: "TestProviderReactor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::TestProviderState::Struct",

		CanonicalName: "StateTestProviderState",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::UIState::Reactor::Command::Command",

		CanonicalName: "Command",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::UIState::Reactor::Handle::Handle",

		CanonicalName: "Handle",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::UIState::Reactor::UIStateReactor::UIStateReactor",

		CanonicalName: "UIStateReactor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::UIState::Struct",

		CanonicalName: "StateUIState",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::WorkspaceState::WorkspaceState::Reactor::Command::Command",

		CanonicalName: "Command",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::WorkspaceState::WorkspaceState::Reactor::Handle::Handle",

		CanonicalName: "Handle",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::WorkspaceState::WorkspaceState::Reactor::Snapshot::Struct",

		CanonicalName: "ReactorSnapshotRowType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::WorkspaceState::WorkspaceState::Reactor::WorkspaceStateReactor::WorkspaceStateReactor",

		CanonicalName: "WorkspaceStateReactor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::WorkspaceState::WorkspaceState::WindowFocusTransition::Struct",

		CanonicalName: "WorkspaceStateWindowFocusTransition",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::WorkspaceState::WorkspaceState::Workspace::Struct",

		CanonicalName: "WorkspaceStateWorkspace",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::WorkspaceState::WorkspaceState::Struct",

		CanonicalName: "WorkspaceStateWorkspaceStateRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::WorkspaceState::WorkspaceState::Struct#2",

		CanonicalName: "WorkspaceStateWorkspaceStateRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Binary::Build::Builder::Scheme::Cache::CacheEntry::Struct",

		CanonicalName: "CacheCacheEntry",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Binary::Build::Builder::Scheme::DNSPort::Struct",

		CanonicalName: "SchemeDNSPort",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Channel_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Binary::Build::Builder::ServiceRegistry::LocalService::Struct",

		CanonicalName: "ServiceRegistryLocalService",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Binary::Build::Builder::ServiceRegistry::ServiceRegistry::Struct",

		CanonicalName: "ServiceRegistryServiceRegistry",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Registry_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Binary::Build::Builder::WindowBuild::FolderQuery::Initial",

		CanonicalName: "Initial",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Binary::Build::Support::CertificateManager::CertificateInfo::Struct",

		CanonicalName: "CertificateManagerCertificateInfo",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Binary::Build::Support::CertificateManager::CertificateManager::Struct",

		CanonicalName: "CertificateManagerCertificateManager",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Binary::Build::Support::CertificateManager::CertValidityResult::Struct",

		CanonicalName: "CertificateManagerCertValidityResult",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Binary::Build::Support::CertificateManager::ServerCertData::Struct",

		CanonicalName: "CertificateManagerServerCertData",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Binary::Build::Support::DNSCommands::DTO::DNSHealthStatus::Struct",

		CanonicalName: "DTODNSHealthStatus",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Binary::Build::Support::DNSCommands::DTO::DNSResolutionResult::Struct",

		CanonicalName: "DTODNSResolutionResult",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Binary::Build::Support::DNSCommands::DTO::DNSServerInfo::Struct",

		CanonicalName: "DTODNSServerInfo",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Binary::Build::Support::DNSCommands::DTO::ForwardAllowList::Struct",

		CanonicalName: "DTOForwardAllowList",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Collection_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Binary::Build::Support::DNSCommands::DTO::ZoneInfo::Struct",

		CanonicalName: "DTOZoneInfo",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Binary::Build::Support::DNSCommands::DTO::ZoneRecord::Struct",

		CanonicalName: "DTOZoneRecord",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Binary::Host::DebugREPL::Alerts::Record",

		CanonicalName: "Record",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Binary::Host::DebugREPL::Callbacks::Slot",

		CanonicalName: "Slot",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Slot",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Binary::Host::DebugREPL::Forms::Alert::Options",

		CanonicalName: "Options",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Binary::Host::DebugREPL::Forms::Snapshot::Configuration::Layer",

		CanonicalName: "Layer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Binary::Host::DebugREPL::Forms::Snapshot::Documents::Live",

		CanonicalName: "Live",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Binary::Host::DebugREPL::Reply::Failure",

		CanonicalName: "Failure",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Binary::Host::DebugREPL::Request::Struct",

		CanonicalName: "DebugREPLRequestRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Binary::Host::DeepLink::Parse::Outcome::Struct",

		CanonicalName: "ParseOutcomeRowType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Binary::Host::SingleInstance::Forward::SendFailure::Enum",

		CanonicalName: "ForwardSendFailure",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Binary::Host::SingleInstance::Lock::Guard::Struct",

		CanonicalName: "LockGuard",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Constraint_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Binary::Host::SingleInstance::Lock::ReadFailure::Enum",

		CanonicalName: "LockReadFailure",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Binary::Host::SingleInstance::Lock::Record::Struct",

		CanonicalName: "LockRecordRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Binary::Host::SingleInstance::Lock::State::Owned::Struct",

		CanonicalName: "StateOwned",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Binary::Host::SingleInstance::Startup::Claim::Recovery",

		CanonicalName: "Recovery",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Statement",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Binary::Host::SingleInstance::Startup::ClaimOutcome::Enum",

		CanonicalName: "StartupClaimOutcome",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Binary::Initialize::CLIParse::Outcome::Struct",

		CanonicalName: "CLIParseOutcomeRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Binary::Initialize::StateBuild::StateBuildConfig::Struct",

		CanonicalName: "StateBuildConfiguration",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Binary::IPC::Workspace::VineSubscribeCommand::NotificationFramePayload::Struct",

		CanonicalName: "VineSubscribeCommandNotificationFramePayload",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Binary::IPC::Workspace::WorkSpaceFolderCommand::WorkSpaceFolderPayload::Struct",

		CanonicalName: "WorkSpaceFolderCommandWorkSpaceFolderPayloadRowType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Binary::Main::Entry::Parse::Outcome::Struct",

		CanonicalName: "ParseOutcomeRowType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Binary::Main::Entry::Parse::Run::RuntimeConfig::Config",

		CanonicalName: "Configuration",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_FullWord",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Binary::Main::Entry::State::Prepared::Struct",

		CanonicalName: "StatePrepared",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Boundary::Summary::Struct",

		CanonicalName: "BoundarySummaryRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::CLI::LaunchOverrides::Struct",

		CanonicalName: "CLILaunchOverrides",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::CLI::Root::Struct",

		CanonicalName: "CLIRootRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::CLI::Run::Outcome::Enum",

		CanonicalName: "RunOutcomeEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::CLI::Verb::Enum",

		CanonicalName: "CLIVerbEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Command::Composition::Relay",

		CanonicalName: "Relay",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Command::Composition::Relay#2",

		CanonicalName: "Relay",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Composite",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Command::Relay::CommandRelay::Trait",

		CanonicalName: "RelayCommandRelay",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Command::Relay::SkyCommandRelay::Struct",

		CanonicalName: "RelaySkyCommandRelay",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Core::MountainEnvironment::Types::MountainEnvironment::Struct",

		CanonicalName: "TypesMountainEnvironment",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Environment_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Core::Utility::EnhanceShellEnvironment::State::Probe::Struct",

		CanonicalName: "StateProbe",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Core::Utility::ProcessMetrics::CPUPercent::FileTime",

		CanonicalName: "FileTime",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Interface::OutputProvider::ChannelContent::Types::ChannelsState::Type",

		CanonicalName: "TypesChannelsStateTypeType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Collection_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Interface::OutputProvider::ChannelContent::Types::ChannelsState::Type#2",

		CanonicalName: "TypesChannelsStateTypeType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Interface::OutputProvider::ChannelVisibility::Types::ChannelsState::Type",

		CanonicalName: "TypesChannelsStateTypeType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Collection_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Interface::OutputProvider::ChannelVisibility::Types::ChannelsState::Type#2",

		CanonicalName: "TypesChannelsStateTypeType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Interface::TreeViewProvider::StatePersistence::TreeViewsState::Type",

		CanonicalName: "StatePersistenceTreeViewsState",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Collection_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Interface::UserInterfaceProvider::Types::UserInterfaceRequest::Struct",

		CanonicalName: "TypesUserInterfaceRequest",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Interface::WebviewProvider::Cache::State::Entry::Struct",

		CanonicalName: "StateEntryRowType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Interface::WebviewProvider::Messaging::Types::WebviewMessage::Struct",

		CanonicalName: "TypesWebviewMessage",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Interface::WebviewProvider::Messaging::Types::WebviewMessageContext::Struct",

		CanonicalName: "TypesWebviewMessageContextRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Context_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Interface::WebviewProvider::Types::WebviewMessageContext::Struct",

		CanonicalName: "TypesWebviewMessageContextRowType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Context_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Interface::WebviewProvider::WebviewLifecycleState::Enum",

		CanonicalName: "WebviewProviderWebviewLifecycleState",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Interface::WebviewProvider::WebviewMessage::Struct",

		CanonicalName: "WebviewProviderWebviewMessageRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Language::KeybindingProvider::State::KeybindingRule::Struct",

		CanonicalName: "StateKeybindingRule",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Constraint_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Language::LanguageFeatureProvider::DataTransfer::Guard::RequestGuard::Struct",

		CanonicalName: "GuardRequestGuardRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Constraint_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Language::LanguageFeatureProvider::DataTransfer::State::FileKey::Type",

		CanonicalName: "StateFileKey",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Property_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Dispatch::InvokeProvider::State::CancelOnDrop::Struct",

		CanonicalName: "StateCancelOnDrop",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Language::LanguageFeatureProvider::Lifecycle::Types::InlineList::Struct",

		CanonicalName: "TypesInlineList",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Collection_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Language::LanguageFeatureProvider::Lifecycle::Types::Kind::Enum",

		CanonicalName: "TypesKindEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Language::LanguageFeatureProvider::Lifecycle::Types::Phase::Enum",

		CanonicalName: "TypesPhaseEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Language::LanguageFeatureProvider::Lifecycle::Types::Provider::Struct",

		CanonicalName: "TypesProvider",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Language::LanguageFeatureProvider::Lifecycle::Types::Registry::Struct",

		CanonicalName: "TypesRegistryRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Registry_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Language::LanguageFeatureProvider::Lifecycle::Types::Session::Struct",

		CanonicalName: "TypesSession",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Language::LanguageFeatureProvider::SyntaxHighlighting::Code::Declaration",

		CanonicalName: "Declaration",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Declaration",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Language::LanguageFeatureProvider::SyntaxHighlighting::Code::State",

		CanonicalName: "State",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Language::LanguageFeatureProvider::SyntaxHighlighting::CodeSpec::Spec",

		CanonicalName: "Spec",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Language::LanguageFeatureProvider::SyntaxHighlighting::Languages::Language",

		CanonicalName: "Language",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Language::LanguageFeatureProvider::SyntaxHighlighting::Python::Declaration",

		CanonicalName: "Declaration",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Declaration",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Language::LanguageFeatureProvider::SyntaxHighlighting::Python::State",

		CanonicalName: "State",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Language::LanguageFeatureProvider::SyntaxHighlighting::Shell::Declaration",

		CanonicalName: "Declaration",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Declaration",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Language::LanguageFeatureProvider::SyntaxHighlighting::Shell::State",

		CanonicalName: "State",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Language::LanguageFeatureProvider::SyntaxHighlighting::Sink::Sink",

		CanonicalName: "Sink",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Language::LanguageFeatureProvider::SyntaxHighlighting::Theme::Style",

		CanonicalName: "Style",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Language::LanguageFeatureProvider::SyntaxHighlighting::Theme::Scope",

		CanonicalName: "Scope",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Scope",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Language::ReactorProviders::Proactor::Config::Config",

		CanonicalName: "Configuration",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_FullWord",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Language::ReactorProviders::Proactor::Event::CompletionEvent",

		CanonicalName: "CompletionEvent",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Language::ReactorProviders::Proactor::Invocation::Target",

		CanonicalName: "Target",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Language::ReactorProviders::Proactor::Invocation::Invocation",

		CanonicalName: "Invocation",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Language::ReactorProviders::Proactor::Invocation::ProtocolInvocation",

		CanonicalName: "ProtocolInvocation",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Language::ReactorProviders::Proactor::Invocation::InvokerFuture",

		CanonicalName: "InvokerFuture",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Language::ReactorProviders::Proactor::Invocation::Invoker",

		CanonicalName: "Invoker",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Language::ReactorProviders::Proactor::Invocation::ProtocolInvoker",

		CanonicalName: "ProtocolInvoker",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Language::ReactorProviders::Proactor::Metrics::Metrics",

		CanonicalName: "Metrics",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Language::ReactorProviders::Proactor::Outcome::ProviderError",

		CanonicalName: "ProviderError",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Language::ReactorProviders::Proactor::Outcome::ProviderGap",

		CanonicalName: "ProviderGap",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Placeholder",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Language::ReactorProviders::Proactor::Outcome::Outcome",

		CanonicalName: "Outcome",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Language::ReactorProviders::Proactor::Policy::Policy",

		CanonicalName: "Policy",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Language::ReactorProviders::Proactor::Runtime::Runtime",

		CanonicalName: "Runtime",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Language::ReactorProviders::Proactor::Runtime::Pending",

		CanonicalName: "Pending",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Placeholder",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Language::ReactorProviders::Proactor::State::ProviderReply",

		CanonicalName: "ProviderReply",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Language::ReactorProviders::Proactor::State::ProviderFailure",

		CanonicalName: "ProviderFailure",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Language::ReactorProviders::Proactor::State::State",

		CanonicalName: "State",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Language::ReactorProviders::Proactor::State::ProviderProactor",

		CanonicalName: "ProviderProactor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Language::ReactorProviders::Providers::APIDescriptor::APIDescriptor",

		CanonicalName: "APIDescriptor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Language::ReactorProviders::Providers::Catalog::Catalog",

		CanonicalName: "Catalog",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Language::ReactorProviders::Providers::Catalog::KindBuilder",

		CanonicalName: "KindBuilder",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Language::ReactorProviders::Providers::Descriptor::Descriptor",

		CanonicalName: "Descriptor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Language::ReactorProviders::Providers::Gap::Gap",

		CanonicalName: "Gap",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Placeholder",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Language::ReactorProviders::Providers::ProtocolDescriptor::ProtocolMethod",

		CanonicalName: "ProtocolMethod",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Language::ReactorProviders::Providers::ProtocolDescriptor::ProtocolDescriptor",

		CanonicalName: "ProtocolDescriptor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Language::ReactorProviders::Providers::RegistrationWire::RegistrationWire",

		CanonicalName: "RegistrationWire",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Language::ReactorProviders::Providers::Summary::Summary",

		CanonicalName: "Summary",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Language::ReactorProviders::Test::DropFlag",

		CanonicalName: "DropFlag",

		NewPath: None,

		Classification: "Test_Reviewed_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Runtime::DiagnosticProvider::Cache::State",

		CanonicalName: "State",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Runtime::DiagnosticProvider::Export::Format",

		CanonicalName: "Format",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Runtime::DiagnosticProvider::Filter::Spec",

		CanonicalName: "Spec",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Runtime::DiagnosticProvider::Filter::HistoryQuery",

		CanonicalName: "HistoryQuery",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Runtime::DiagnosticProvider::History::Entry::Struct",

		CanonicalName: "HistoryEntryRowType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Runtime::DiagnosticProvider::History::State",

		CanonicalName: "State",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Runtime::DiagnosticProvider::Suppression::Rule::Struct",

		CanonicalName: "SuppressionRuleRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Constraint_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Runtime::DiagnosticProvider::Suppression::RegistryState",

		CanonicalName: "RegistryState",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Runtime::Terminal::Discovery::HostProbe::HostProbe",

		CanonicalName: "HostProbe",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Runtime::Terminal::Types::Injection::Struct",

		CanonicalName: "TypesInjection",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Runtime::TerminalEnvironmentCollection::Types::ExtensionCollection::Struct",

		CanonicalName: "TypesExtensionCollection",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Collection_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Runtime::TerminalEnvironmentCollection::Types::Mutator::Struct",

		CanonicalName: "TypesMutator",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Runtime::TerminalEnvironmentCollection::Types::MutatorType::Enum",

		CanonicalName: "TypesMutatorType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Runtime::TerminalProvider::Contract::ImplTerminalProvider::TerminalDataEvent::Struct",

		CanonicalName: "ImplTerminalProviderTerminalDataEvent",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Runtime::TerminalProvider::Extensions::ExtensionTerminal::Struct",

		CanonicalName: "ExtensionsExtensionTerminal",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Runtime::TerminalProvider::Output::ReplayRouter::ShardHandle",

		CanonicalName: "ShardHandle",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Runtime::TerminalProvider::Output::ReplayRouter::ReplayRouter",

		CanonicalName: "ReplayRouter",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Runtime::TerminalProvider::Output::ReplayShard::TerminalReplay",

		CanonicalName: "TerminalReplay",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Partition",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Runtime::TerminalProvider::Output::ReplayShard::ReplayCommand",

		CanonicalName: "ReplayCommand",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Runtime::TerminalProvider::Output::ReplayShard::ReplayEvent",

		CanonicalName: "ReplayEvent",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Runtime::TerminalProvider::Output::ReplayShard::ReplayShard",

		CanonicalName: "ReplayShard",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Partition",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Runtime::TestProvider::TestControllerState::Struct",

		CanonicalName: "TestProviderTestControllerState",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Runtime::TestProvider::TestResult::Struct",

		CanonicalName: "TestProviderTestResultRowType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Runtime::TestProvider::TestRun::Struct",

		CanonicalName: "TestProviderTestRun",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Runtime::TestProvider::TestRunStatus::Enum",

		CanonicalName: "TestProviderTestRunStatusEnumType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Transport::IPCProvider::Queue::State::Entry::Struct",

		CanonicalName: "StateEntryRowType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Transport::IPCProvider::ReactorBestEffort::BestEffortMetrics::BestEffortMetrics",

		CanonicalName: "BestEffortMetrics",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Transport::IPCProvider::ReactorBestEffort::Config::Config",

		CanonicalName: "Configuration",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_FullWord",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Transport::IPCProvider::ReactorBestEffort::Gap::Gap",

		CanonicalName: "Gap",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Placeholder",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Transport::IPCProvider::ReactorBestEffort::GapKind::GapKind",

		CanonicalName: "GapKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Transport::IPCProvider::ReactorBestEffort::Job::Job",

		CanonicalName: "Job",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Transport::IPCProvider::ReactorBestEffort::Lane::Lane",

		CanonicalName: "Lane",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Transport::IPCProvider::ReactorBestEffort::Proactor::Proactor",

		CanonicalName: "Proactor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Transport::IPCProvider::ReactorBestEffort::State::State",

		CanonicalName: "State",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Transport::IPCProvider::ReactorBestEffort::Test::Support::FakeError",

		CanonicalName: "FakeError",

		NewPath: None,

		Classification: "Test_Reviewed_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Transport::IPCProvider::ReactorBestEffort::Test::Support::FakeTransport",

		CanonicalName: "FakeTransport",

		NewPath: None,

		Classification: "Test_Reviewed_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Transport::IPCProvider::ReactorBestEffort::Transport::Transport",

		CanonicalName: "Transport",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Transport::IPCProvider::ReactorBestEffort::VineTransport::VineTransport",

		CanonicalName: "VineTransport",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Transport::IPCProvider::ReactorBestEffort::WorkerGuard::WorkerGuard",

		CanonicalName: "WorkerGuard",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Transport::IPCProvider::Types::DedupEntry::Struct",

		CanonicalName: "TypesDedupEntry",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Transport::IPCProvider::Types::PriorityState::Struct",

		CanonicalName: "TypesPriorityState",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Transport::IPCProvider::Types::PriorityWaiter::Struct",

		CanonicalName: "TypesPriorityWaiter",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Transport::StorageProvider::Compression::OpenOutcome::Enum",

		CanonicalName: "CompressionOpenOutcome",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Transport::StorageProvider::Debouncer::CountingWriter::Struct",

		CanonicalName: "DebouncerCountingWriter",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Workspace::CommandProvider::Contract::ImplExecutor::Diagnostics::GapKind",

		CanonicalName: "GapKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Workspace::CommandProvider::Contract::ImplExecutor::Diagnostics::Gap",

		CanonicalName: "Gap",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Placeholder",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Workspace::CommandProvider::Contract::ImplExecutor::Diagnostics::Snapshot",

		CanonicalName: "Snapshot",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Workspace::CommandProvider::Contract::ImplExecutor::Diagnostics::State",

		CanonicalName: "State",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Workspace::CommandProvider::Contract::ImplExecutor::Diagnostics::Recorder",

		CanonicalName: "Recorder",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Workspace::CommandProvider::Contract::ImplExecutor::RelayRendererCommandTest::StubRelay",

		CanonicalName: "StubRelay",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Workspace::CommandProvider::Types::CommandHandler::Enum",

		CanonicalName: "TypesCommandHandler",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Workspace::ConfigurationProvider::Loading::State::CachedSettingsValue::Struct",

		CanonicalName: "StateCachedSettingsValue",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Workspace::ConfigurationProvider::Runtime::Change::Change",

		CanonicalName: "Change",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Workspace::ConfigurationProvider::Runtime::Layers::Layers",

		CanonicalName: "Layers",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Workspace::ConfigurationProvider::Runtime::Scope::Scope",

		CanonicalName: "Scope",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Scope",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Workspace::ConfigurationProvider::Runtime::Validate::Issue",

		CanonicalName: "Issue",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Workspace::ConfigurationProvider::UpdateValue::PendingFdConfigurationSave::PendingEntry",

		CanonicalName: "PendingEntry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Workspace::CustomEditorProvider::Registry::ProviderCapabilitiesOf::Struct",

		CanonicalName: "RegistryProviderCapabilitiesOf",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Workspace::CustomEditorProvider::Types::CustomEditorDocumentState::Struct",

		CanonicalName: "TypesCustomEditorDocumentState",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Workspace::CustomEditorProvider::Types::CustomEditorEdit::Struct",

		CanonicalName: "TypesCustomEditorEdit",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Workspace::CustomEditorProvider::Types::CustomEditorNavigationState::Struct",

		CanonicalName: "TypesCustomEditorNavigationState",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Workspace::CustomEditorProvider::Types::CustomEditorNavigationState::Change",

		CanonicalName: "Change",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Workspace::CustomEditorProvider::Types::CustomEditorPhase::Enum",

		CanonicalName: "TypesCustomEditorPhase",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Workspace::FileSystemProvider::Registry::Types::Registration::Struct",

		CanonicalName: "TypesRegistration",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Workspace::FileSystemProvider::Registry::Types::State::Struct",

		CanonicalName: "TypesStateRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Workspace::FileWatcherIgnore::IgnoreSegments::Cached",

		CanonicalName: "Cached",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Workspace::FileWatcherProvider::State::Deferred::DeferredWatcher::Struct",

		CanonicalName: "DeferredDeferredWatcher",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Workspace::FileWatcherProvider::State::Filters::WatchFilter::Struct",

		CanonicalName: "FiltersWatchFilter",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Workspace::FileWatcherProvider::State::Watchers::DedupKey::Type",

		CanonicalName: "WatchersDedupKey",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Workspace::FileWatcherProvider::State::Watchers::WatcherEntry::Struct",

		CanonicalName: "WatchersWatcherEntry",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Workspace::FileWatcherProvider::State::Watchers::WatcherState::Struct",

		CanonicalName: "WatchersWatcherState",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Workspace::SearchProvider::Contract::ImplSearch::Reactor::Degradation::GapKind",

		CanonicalName: "GapKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Workspace::SearchProvider::Contract::ImplSearch::Reactor::Degradation::Gap",

		CanonicalName: "Gap",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Placeholder",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Workspace::SearchProvider::Contract::ImplSearch::Reactor::Degradation::Snapshot",

		CanonicalName: "Snapshot",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Workspace::SearchProvider::Contract::ImplSearch::Reactor::Degradation::State",

		CanonicalName: "State",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Workspace::SearchProvider::Contract::ImplSearch::Reactor::Degradation::Recorder",

		CanonicalName: "Recorder",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Workspace::SearchProvider::Helpers::SearchLane::SearchLane",

		CanonicalName: "SearchLane",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Workspace::SearchProvider::Helpers::SearchTopK::Struct",

		CanonicalName: "HelpersSearchTopK",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Workspace::SearchProvider::Helpers::SearchTopK::Retained",

		CanonicalName: "Retained",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Workspace::SearchProvider::Types::CaptureGroup::Struct",

		CanonicalName: "TypesCaptureGroupRowType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Group_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Workspace::SearchProvider::Types::ColumnRange::Struct",

		CanonicalName: "TypesColumnRangeRowType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Workspace::SearchProvider::Types::FileMatch::Struct",

		CanonicalName: "TypesFileMatchRowType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Workspace::SearchProvider::Types::PerFileSink::Struct",

		CanonicalName: "TypesPerFileSink",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Workspace::SearchProvider::Types::SearchResults::Struct",

		CanonicalName: "TypesSearchResultsRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Workspace::SearchProvider::Types::SearchResults::Struct#2",

		CanonicalName: "TypesSearchResultsRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Workspace::SearchProvider::Types::TextMatch::Struct",

		CanonicalName: "TypesTextMatchRowType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Workspace::SearchProvider::Types::TextSearchOptions::Struct",

		CanonicalName: "TypesTextSearchOptionsRowType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Workspace::SearchProvider::Types::TextSearchQuery::Struct",

		CanonicalName: "TypesTextSearchQueryRowType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Workspace::WorkspaceProvider::Cache::FindFilesCacheEntry::Struct",

		CanonicalName: "CacheFindFilesCacheEntry",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Workspace::WorkspaceProvider::Cache::FindFilesCacheKey::Struct",

		CanonicalName: "CacheFindFilesCacheKey",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Property_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Workspace::WorkspaceProvider::Contract::ImplWorkspaceProvider::SingleFlightRole",

		CanonicalName: "SingleFlightRole",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Workspace::WorkspaceProvider::Contract::ImplWorkspaceProvider::LeaderGuard",

		CanonicalName: "LeaderGuard",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Workspace::WorkspaceProvider::ParseWorkspaceFile::Struct",

		CanonicalName: "WorkspaceProviderParseWorkspaceFile",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Workspace::WorkspaceProvider::Search::Session::SearchInvocation::Struct",

		CanonicalName: "SessionSearchInvocation",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Workspace::WorkspaceProvider::Search::Session::SearchSessionGuard::Struct",

		CanonicalName: "SessionSearchSessionGuard",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Constraint_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Environment::Workspace::WorkspaceProvider::ToWorkspaceFolders::Folder::Struct",

		CanonicalName: "ToWorkspaceFoldersFolder",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ExtensionManagement::Gallery::Options::Query_Options::Struct",

		CanonicalName: "OptionsQuery_Options",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ExtensionManagement::Gallery::Version::Candidate::Version_Candidate::Struct",

		CanonicalName: "CandidateVersion_Candidate",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ExtensionManagement::Scanner::Test::ManifestProjectionParity::Case",

		CanonicalName: "Case",

		NewPath: None,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ExtensionManagement::VSIXInstaller::Contract::InstallError::Enum",

		CanonicalName: "ContractInstallError",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ExtensionManagement::VSIXInstaller::Contract::InstallOutcome::Struct",

		CanonicalName: "ContractInstallOutcome",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ExtensionManagement::VSIXInstaller::Contract::ManifestFacts::Struct",

		CanonicalName: "ContractManifestFacts",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ExtensionManagement::VSIXInstaller::Contract::SignatureReport::Trust",

		CanonicalName: "Trust",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ExtensionManagement::VSIXInstaller::Contract::SignatureReport::Struct",

		CanonicalName: "ContractSignatureReport",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ExtensionManagement::VSIXInstaller::Verify::Cms_SignedData::Signer",

		CanonicalName: "Signer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ExtensionManagement::VSIXInstaller::Verify::Cms_SignedData::Tlv",

		CanonicalName: "Tlv",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ExtensionManagement::VSIXInstaller::Verify::Signature_Manifest::Entry",

		CanonicalName: "Entry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ExtensionManagement::VSIXInstaller::Verify::Signature_Manifest::Struct",

		CanonicalName: "VerifySignature_Manifest",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ExtHostRPC::MainThreadCommandsShape::$executeCommand::Struct",

		CanonicalName: "executeCommand",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::FactTable::Contract::Trait::Trait",

		CanonicalName: "FactTableContract",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::FactTable::Shapes::Constant_Row::Struct",

		CanonicalName: "ShapesConstant_Row",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::FactTable::Shapes::Lifecycle_Row::Struct",

		CanonicalName: "ShapesLifecycle_Row",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::FactTable::Tables::Rest::AgentDirectories::Struct",

		CanonicalName: "RestAgentDirectories",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::FactTable::Tables::Rest::Constants::Struct",

		CanonicalName: "RestConstants",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::FactTable::Tables::Rest::Lifecycle::Struct",

		CanonicalName: "RestLifecycle",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::FactTable::Tables::Rest::TauriConfig::Struct",

		CanonicalName: "TauriConfiguration",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::FeatureAvailability::Fallback::NoticeFields",

		CanonicalName: "NoticeFields",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::FeatureAvailability::Fallback::Notice",

		CanonicalName: "Notice",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::FeatureAvailability::Report::Status",

		CanonicalName: "Status",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::FeatureAvailability::Report::CapabilityStatus",

		CanonicalName: "CapabilityStatus",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::FeatureAvailability::Report::Counts",

		CanonicalName: "Counts",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::FeatureAvailability::Report::Report",

		CanonicalName: "Report",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::FeatureAvailability::Select::Selection",

		CanonicalName: "Selection",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::FileSystem::Struct::Struct",

		CanonicalName: "MountainFileSystem",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::AdvancedFeatures::CachedMessage::Struct",

		CanonicalName: "AdvancedFeaturesCachedMessage",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::AdvancedFeatures::CollaborationPermissions::Struct",

		CanonicalName: "AdvancedFeaturesCollaborationPermissions",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::AdvancedFeatures::CollaborationSession::Struct",

		CanonicalName: "AdvancedFeaturesCollaborationSession",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::AdvancedFeatures::Features::Struct",

		CanonicalName: "AdvancedFeaturesFeatures",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::AdvancedFeatures::MessageCache::Struct",

		CanonicalName: "AdvancedFeaturesMessageCache",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Storage_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::AdvancedFeatures::PerformanceStats::Struct",

		CanonicalName: "AdvancedFeaturesPerformanceStats",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::Cancellation::State::Admission::Struct",

		CanonicalName: "StateAdmission",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::Cancellation::State::Eviction::Evicted",

		CanonicalName: "Evicted",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::Cancellation::State::Eviction::Report",

		CanonicalName: "Report",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::Cancellation::State::Eviction::Candidate",

		CanonicalName: "Candidate",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::Cancellation::State::Eviction::Diagnostics::GapKind",

		CanonicalName: "GapKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::Cancellation::State::Eviction::Diagnostics::Gap",

		CanonicalName: "Gap",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Placeholder",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::Cancellation::State::Eviction::Diagnostics::Snapshot",

		CanonicalName: "Snapshot",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::Cancellation::State::Eviction::Diagnostics::State",

		CanonicalName: "State",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::Cancellation::State::Eviction::Diagnostics::Recorder",

		CanonicalName: "Recorder",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::Cancellation::State::InFlight::Struct",

		CanonicalName: "StateInFlight",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::Cancellation::State::Registry::Type",

		CanonicalName: "StateRegistryType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Collection_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::ChannelServer::Contract::ChannelFrame::Struct",

		CanonicalName: "ContractChannelFrame",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::ChannelServer::Contract::ChannelReply::Struct",

		CanonicalName: "ContractChannelReply",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::ChannelServer::Contract::Shared::Type",

		CanonicalName: "ContractShared",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::ChannelServer::Dispatch::Command::Request",

		CanonicalName: "Request",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::ChannelServer::Protocol::Shape::Frame::Enum",

		CanonicalName: "ShapeFrame",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::ChannelServer::Registry::Published::Struct",

		CanonicalName: "RegistryPublished",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::ChannelServer::Registry::Reply::Struct",

		CanonicalName: "RegistryReplyRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::ChannelServer::Server::Begin::Enum",

		CanonicalName: "ServerBegin",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::ChannelServer::Server::CallKind::Enum",

		CanonicalName: "ServerCallKind",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::ChannelServer::Server::Listener::Struct",

		CanonicalName: "ServerListener",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::ChannelServer::Server::Server::Struct",

		CanonicalName: "ServerServer",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::ChannelServer::StorageChannel::Outcome::Struct",

		CanonicalName: "StorageChannelOutcomeRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::ChannelServer::VQL::Model::Value::Enum",

		CanonicalName: "ModelValueEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::CommandDescriptor::CommandDescriptor::Struct",

		CanonicalName: "CommandDescriptor",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &["CommandDescriptorContext", "CommandDescriptorRow"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::CommandDescriptor::Context::Enum",

		CanonicalName: "CommandDescriptorContext",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::CommandDescriptor::Row::Struct",

		CanonicalName: "CommandDescriptorRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &["CommandDescriptorContext"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::Common::ConnectionStatus::ConnectionState::Enum",

		CanonicalName: "ConnectionStatusConnectionState",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::Common::ConnectionStatus::Struct",

		CanonicalName: "CommonConnectionStatus",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::Common::HealthStatus::HealthIssue::Enum",

		CanonicalName: "HealthStatusHealthIssue",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::Common::HealthStatus::HealthMonitor::Struct",

		CanonicalName: "HealthStatusHealthMonitor",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::Common::HealthStatus::SeverityLevel::Enum",

		CanonicalName: "HealthStatusSeverityLevelEnumType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::Common::MessageType::IPCCommand::Enum::Enum",

		CanonicalName: "MessageTypeIPCCommandEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::Common::MessageType::IPCCommand::Struct",

		CanonicalName: "MessageTypeIPCCommandRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::Common::MessageType::IPCMessage::Struct",

		CanonicalName: "MessageTypeIPCMessage",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::Common::MessageType::IPCResponse::Struct",

		CanonicalName: "MessageTypeIPCResponse",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::Common::MessageType::MessagePriority::Enum",

		CanonicalName: "MessageTypeMessagePriorityEnumType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::Common::PerformanceMetrics::PerformanceMetrics::Struct",

		CanonicalName: "PerformanceMetricsPerformanceMetrics",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::Common::PerformanceMetrics::ThroughputMetrics::Struct",

		CanonicalName: "PerformanceMetricsThroughputMetrics",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::Common::ServiceInfo::ServiceEndpoint::Struct",

		CanonicalName: "ServiceInfoServiceEndpoint",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Channel_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::Common::ServiceInfo::ServiceInfo::Struct",

		CanonicalName: "ServiceInfoServiceInfo",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::Common::ServiceInfo::ServicePerformance::Struct",

		CanonicalName: "ServiceInfoServicePerformance",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::Common::ServiceInfo::ServiceRegistry::Struct",

		CanonicalName: "ServiceInfoServiceRegistryRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Registry_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::Common::ServiceInfo::ServiceState::Enum",

		CanonicalName: "ServiceInfoServiceStateEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::ConfigurationBridge::ConfigurationStatus::Struct",

		CanonicalName: "ConfigurationBridgeConfigurationStatus",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::ConfigurationBridge::Struct",

		CanonicalName: "IPCConfigurationBridge",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::DevLog::Dedup::DedupState::Record::Struct",

		CanonicalName: "DedupStateRecordRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::NotificationProgress::Actor::PendingUpdate",

		CanonicalName: "PendingUpdate",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::NotificationProgress::Actor::ActiveItem",

		CanonicalName: "ActiveItem",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::NotificationProgress::Actor::NotificationProgressActor",

		CanonicalName: "NotificationProgressActor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::NotificationProgress::Command::Command",

		CanonicalName: "Command",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::NotificationProgress::Config::Config",

		CanonicalName: "Configuration",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_FullWord",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::NotificationProgress::Event::EmitKind",

		CanonicalName: "EmitKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::NotificationProgress::Event::Event",

		CanonicalName: "Event",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::NotificationProgress::Handle::Emitter",

		CanonicalName: "Emitter",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::NotificationProgress::Handle::Handle",

		CanonicalName: "Handle",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::NotificationProgress::Outcome::BeginOutcome",

		CanonicalName: "BeginOutcome",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::NotificationProgress::Outcome::UpdateOutcome",

		CanonicalName: "UpdateOutcome",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::NotificationProgress::Outcome::EndOutcome",

		CanonicalName: "EndOutcome",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::NotificationProgress::Outcome::CancelOutcome",

		CanonicalName: "CancelOutcome",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::NotificationProgress::Outcome::ShutdownOutcome",

		CanonicalName: "ShutdownOutcome",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::NotificationProgress::Status::ActiveSummary",

		CanonicalName: "ActiveSummary",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::NotificationProgress::Status::Metrics",

		CanonicalName: "Metrics",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::NotificationProgress::Status::HistoryKind",

		CanonicalName: "HistoryKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::NotificationProgress::Status::HistoryEntry",

		CanonicalName: "HistoryEntry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::NotificationProgress::Status::Status",

		CanonicalName: "Status",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::ReactorCodecs::Codecs::Codecs",

		CanonicalName: "Codecs",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::ReactorCodecs::DescriptorArg::DescriptorArgSource",

		CanonicalName: "DescriptorArgumentSource",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Property_FullWord",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::ReactorCodecs::DescriptorArg::DescriptorArg",

		CanonicalName: "DescriptorArgument",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_FullWord",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::ReactorCodecs::DescriptorCodec::Validation",

		CanonicalName: "Validation",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::ReactorCodecs::DescriptorCodec::DescriptorCodec",

		CanonicalName: "DescriptorCodec",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::ReactorCodecs::MethodCodec::MethodCodec",

		CanonicalName: "MethodCodec",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::ReactorCodecs::MethodCodec::CallCodec",

		CanonicalName: "CallCodec",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::ReactorCodecs::ParamCodec::ParamCodec",

		CanonicalName: "ParamCodec",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::ReactorCodecs::Summary::Summary",

		CanonicalName: "Summary",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::ReactorConformance::Providers::Active::DropFlag",

		CanonicalName: "DropFlag",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::ReactorConformance::Runtime::TempDir",

		CanonicalName: "TempDirectory",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_FullWord",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::ReactorConformance::State::UIState::Pending",

		CanonicalName: "Pending",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::ReactorDescriptor::ArgKind::Enum",

		CanonicalName: "ArgumentKind",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::ReactorDescriptor::ArgSource::Enum",

		CanonicalName: "ArgumentSource",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::ReactorDescriptor::ArgSpec::Struct",

		CanonicalName: "ArgumentSpec",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::ReactorDescriptor::CancelPolicy::Enum",

		CanonicalName: "ReactorDescriptorCancelPolicy",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::ReactorDescriptor::Lane::Enum",

		CanonicalName: "ReactorDescriptorLaneEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::ReactorDescriptor::ResultKind::Enum",

		CanonicalName: "ReactorDescriptorResultKind",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::ReactorObservation::Attributes::State",

		CanonicalName: "State",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::ReactorObservation::Attributes::AttributesReport",

		CanonicalName: "AttributesReport",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::ReactorObservation::Discard::DiscardReport",

		CanonicalName: "DiscardReport",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::ReactorObservation::Failure::Failure",

		CanonicalName: "Failure",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::ReactorObservation::FailureRing::FailureRing",

		CanonicalName: "FailureRing",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::ReactorObservation::Invocation::Token",

		CanonicalName: "Token",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::ReactorObservation::Invocation::Receipt",

		CanonicalName: "Receipt",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::ReactorObservation::Invocation::Pending",

		CanonicalName: "Pending",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Placeholder",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::ReactorObservation::Report::Report",

		CanonicalName: "Report",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::ReactorObservation::SpanAttributes::SpanAttributes",

		CanonicalName: "SpanAttributes",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::ReactorParity::Case::Case",

		CanonicalName: "Case",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::ReactorParity::Catalog::Catalog",

		CanonicalName: "Catalog",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::ReactorParity::Entry::Entry",

		CanonicalName: "Entry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::ReactorParity::Source::Source",

		CanonicalName: "Source",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::ReactorParity::Summary::SourceCount",

		CanonicalName: "SourceCount",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::ReactorParity::Summary::Summary",

		CanonicalName: "Summary",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::ReactorSchema::Canonical::Compiled",

		CanonicalName: "Compiled",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::ReactorSchema::Canonical::Canonical",

		CanonicalName: "Canonical",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::ReactorSchema::Provenance::Sources",

		CanonicalName: "Sources",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::ReactorSchema::Provenance::Record",

		CanonicalName: "Record",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::ReactorSchema::Provenance::Provenance",

		CanonicalName: "Provenance",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::SkyEmit::Coalesce::Emit",

		CanonicalName: "Emit",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::SkyEmit::Coalesce::Envelope",

		CanonicalName: "Envelope",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::SkyEmit::Coalesce::Pending",

		CanonicalName: "Pending",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Placeholder",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::SkyEmit::EmitMeasured::Diagnostics::Gap",

		CanonicalName: "Gap",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Placeholder",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::SkyEmit::EmitMeasured::Diagnostics::Snapshot",

		CanonicalName: "Snapshot",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::SkyEmit::EmitMeasured::Diagnostics::State",

		CanonicalName: "State",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::SkyEmit::EmitMeasured::Diagnostics::Recorder",

		CanonicalName: "Recorder",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::SkyEmit::Test::Test::CountedPayload",

		CanonicalName: "CountedPayload",

		NewPath: None,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::StatusReporter::Health::HealthIssue::Struct",

		CanonicalName: "HealthHealthIssueRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Signal_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::StatusReporter::Health::HealthIssueType::Enum",

		CanonicalName: "HealthHealthIssueType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::StatusReporter::Health::HealthMonitor::Struct",

		CanonicalName: "HealthHealthMonitorRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::StatusReporter::Health::ServiceInfo::Struct",

		CanonicalName: "HealthServiceInfoRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::StatusReporter::Health::ServiceMetrics::Struct",

		CanonicalName: "HealthServiceMetrics",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::StatusReporter::Health::ServiceRegistry::Struct",

		CanonicalName: "HealthServiceRegistryRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Registry_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::StatusReporter::Health::ServiceStatus::Enum",

		CanonicalName: "HealthServiceStatus",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::StatusReporter::Health::SeverityLevel::Enum",

		CanonicalName: "HealthSeverityLevelEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::StatusReporter::Report::ComprehensiveStatusReport::Struct",

		CanonicalName: "ReportComprehensiveStatusReport",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::StatusReporter::Report::ConnectionStatus::Struct",

		CanonicalName: "ReportConnectionStatusRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::StatusReporter::Report::IPCStatusReport::Struct",

		CanonicalName: "ReportIPCStatusReport",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::StatusReporter::Report::MessageStats::Struct",

		CanonicalName: "ReportMessageStats",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::StatusReporter::Report::PerformanceMetrics::Struct",

		CanonicalName: "ReportPerformanceMetricsRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::StatusReporter::Reporter::Struct",

		CanonicalName: "StatusReporterReporter",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::TauriIPCServer::Compression::MessageCompressor::Struct",

		CanonicalName: "CompressionMessageCompressor",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::TauriIPCServer::Connection::ConnectionHandle::Struct",

		CanonicalName: "ConnectionConnectionHandle",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Property_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::TauriIPCServer::Connection::ConnectionHealthChecker::Struct",

		CanonicalName: "ConnectionConnectionHealthChecker",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::TauriIPCServer::Connection::ConnectionPool::Struct",

		CanonicalName: "ConnectionConnectionPool",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::TauriIPCServer::Connection::ConnectionStats::Struct",

		CanonicalName: "ConnectionConnectionStats",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::TauriIPCServer::Security::EncryptedMessage::Struct",

		CanonicalName: "SecurityEncryptedMessage",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::TauriIPCServer::Security::Permission::Struct",

		CanonicalName: "SecurityPermission",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Constraint_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::TauriIPCServer::Security::PermissionManager::Struct",

		CanonicalName: "SecurityPermissionManager",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::TauriIPCServer::Security::Role::Struct",

		CanonicalName: "SecurityRoleRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::TauriIPCServer::Security::SecureMessageChannel::Struct",

		CanonicalName: "SecuritySecureMessageChannel",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Channel_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::TauriIPCServer::Security::SecurityContext::Struct",

		CanonicalName: "SecuritySecurityContext",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Context_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::TauriIPCServer::Security::SecurityEvent::Struct",

		CanonicalName: "SecuritySecurityEvent",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::TauriIPCServer::Security::SecurityEventType::Enum",

		CanonicalName: "SecuritySecurityEventType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::TauriIPCServer::Server::ConnectionStatus::Struct",

		CanonicalName: "ServerConnectionStatusRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::TauriIPCServer::Server::ListenerCallback::Type",

		CanonicalName: "ServerListenerCallbackType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::TauriIPCServer::Server::ListenerCallback::Type#2",

		CanonicalName: "ServerListenerCallbackType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::TauriIPCServer::Server::TauriIPCMessage::Struct",

		CanonicalName: "ServerTauriIPCMessage",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::TauriIPCServer::Server::TauriIPCServer::Dispatch::Fanout::Diagnostics::GapKind",

		CanonicalName: "GapKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::TauriIPCServer::Server::TauriIPCServer::Dispatch::Fanout::Diagnostics::Gap",

		CanonicalName: "Gap",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Placeholder",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::TauriIPCServer::Server::TauriIPCServer::Dispatch::Fanout::Diagnostics::Snapshot",

		CanonicalName: "Snapshot",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::TauriIPCServer::Server::TauriIPCServer::Dispatch::Fanout::Diagnostics::State",

		CanonicalName: "State",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::TauriIPCServer::Server::TauriIPCServer::Dispatch::Fanout::Diagnostics::Recorder",

		CanonicalName: "Recorder",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::TauriIPCServer::Server::TauriIPCServer::Dispatch::IncomingMessage::Test::SharedPayload::Listeners",

		CanonicalName: "Listeners",

		NewPath: None,

		Classification: "Test_Reviewed_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::TauriIPCServer::Server::TauriIPCServer::Dispatch::IncomingMessage::Test::DefaultPath::Listeners",

		CanonicalName: "Listeners",

		NewPath: None,

		Classification: "Test_Reviewed_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::TauriIPCServer::Server::TauriIPCServer::MessageQueue",

		CanonicalName: "MessageQueue",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::TauriIPCServer::Server::TauriIPCServer::Struct",

		CanonicalName: "ServerTauriIPCServer",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindAdvancedSync::Document::ChangeType::Enum",

		CanonicalName: "DocumentChangeType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindAdvancedSync::Document::DocumentChange::Struct",

		CanonicalName: "DocumentDocumentChange",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindAdvancedSync::Document::DocumentSynchronization::Struct",

		CanonicalName: "DocumentDocumentSynchronization",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindAdvancedSync::Document::SynchronizedDocument::Struct",

		CanonicalName: "DocumentSynchronizedDocument",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindAdvancedSync::Document::SyncState::Enum",

		CanonicalName: "DocumentSyncState",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindAdvancedSync::Document::SyncStatus::Struct",

		CanonicalName: "DocumentSyncStatus",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindAdvancedSync::UI::GridLayout::Struct",

		CanonicalName: "UIGridLayout",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindAdvancedSync::UI::LayoutState::Struct",

		CanonicalName: "UILayoutState",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindAdvancedSync::UI::RealTimeUpdate::Struct",

		CanonicalName: "UIRealTimeUpdate",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindAdvancedSync::UI::RealTimeUpdateManager::Struct",

		CanonicalName: "UIRealTimeUpdateManager",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindAdvancedSync::UI::UIStateSynchronization::Struct",

		CanonicalName: "UIUIStateSynchronization",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindAdvancedSync::UI::ViewState::Struct",

		CanonicalName: "UIViewState",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindAdvancedSync::UI::WindAdvancedSync::Reactor::DocumentSync::Command::Command",

		CanonicalName: "Command",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindAdvancedSync::UI::WindAdvancedSync::Reactor::DocumentSync::DocumentSyncReactor::DocumentSyncReactor",

		CanonicalName: "DocumentSyncReactor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindAdvancedSync::UI::WindAdvancedSync::Reactor::DocumentSync::Handle::Handle",

		CanonicalName: "Handle",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindAdvancedSync::UI::WindAdvancedSync::Reactor::PerformanceStats::Command::Command",

		CanonicalName: "Command",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindAdvancedSync::UI::WindAdvancedSync::Reactor::PerformanceStats::Handle::Handle",

		CanonicalName: "Handle",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindAdvancedSync::UI::WindAdvancedSync::Reactor::PerformanceStats::PerformanceStatsReactor::PerformanceStatsReactor",

		CanonicalName: "PerformanceStatsReactor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindAdvancedSync::UI::WindAdvancedSync::Reactor::RealtimeUpdates::Command::Command",

		CanonicalName: "Command",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindAdvancedSync::UI::WindAdvancedSync::Reactor::RealtimeUpdates::Handle::Handle",

		CanonicalName: "Handle",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindAdvancedSync::UI::WindAdvancedSync::Reactor::RealtimeUpdates::RealtimeUpdatesReactor::RealtimeUpdatesReactor",

		CanonicalName: "RealtimeUpdatesReactor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindAdvancedSync::UI::WindAdvancedSync::Reactor::UIState::Command::Command",

		CanonicalName: "Command",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindAdvancedSync::UI::WindAdvancedSync::Reactor::UIState::Handle::Handle",

		CanonicalName: "Handle",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindAdvancedSync::UI::WindAdvancedSync::Reactor::UIState::UIStateReactor::UIStateReactor",

		CanonicalName: "UIStateReactor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindAdvancedSync::UI::WindAdvancedSync::Struct",

		CanonicalName: "UIWindAdvancedSync",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceAdapters::MountainSandboxConfiguration::NLSConfiguration::Struct",

		CanonicalName: "MountainSandboxConfigurationNLSConfiguration",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceAdapters::MountainSandboxConfiguration::ProductConfiguration::Struct",

		CanonicalName: "MountainSandboxConfigurationProductConfiguration",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceAdapters::MountainSandboxConfiguration::Versions::Struct",

		CanonicalName: "MountainSandboxConfigurationVersions",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceAdapters::MountainSandboxConfiguration::Struct",

		CanonicalName: "WindServiceAdaptersMountainSandboxConfiguration",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceAdapters::Types::FilesToWait::Struct",

		CanonicalName: "TypesFilesToWait",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceAdapters::Types::FileToDiff::Struct",

		CanonicalName: "TypesFileToDiff",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceAdapters::Types::FileToOpenOrCreate::Struct",

		CanonicalName: "TypesFileToOpenOrCreate",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceAdapters::Types::Logger::Struct",

		CanonicalName: "TypesLogger",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceAdapters::Types::OSInfo::Struct",

		CanonicalName: "TypesOSInfo",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceAdapters::Types::Profiles::Struct",

		CanonicalName: "TypesProfiles",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceAdapters::WindConfigurationService::Struct",

		CanonicalName: "WindServiceAdaptersWindConfigurationService",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceAdapters::WindDesktopConfiguration::Struct",

		CanonicalName: "WindServiceAdaptersWindDesktopConfiguration",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceAdapters::WindEnvironmentService::Struct",

		CanonicalName: "WindServiceAdaptersWindEnvironmentService",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceAdapters::WindFileService::Struct",

		CanonicalName: "WindServiceAdaptersWindFileService",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceAdapters::WindServiceAdapter::Struct",

		CanonicalName: "WindServiceAdaptersWindServiceAdapter",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceAdapters::WindStorageService::Struct",

		CanonicalName: "WindServiceAdaptersWindStorageService",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::DispatchMatch::Invoke::ForwardToCocoon::Accounting::Kind",

		CanonicalName: "Kind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::DispatchMatch::Invoke::ForwardToCocoon::Accounting::Gap",

		CanonicalName: "Gap",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Placeholder",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::DispatchMatch::Invoke::ForwardToCocoon::Accounting::Snapshot",

		CanonicalName: "Snapshot",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::DispatchMatch::Invoke::ForwardToCocoon::Accounting::State",

		CanonicalName: "State",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::DispatchMatch::Invoke::ForwardToCocoon::Accounting::Recorder",

		CanonicalName: "Recorder",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::DomainFamilyTier",

		CanonicalName: "DomainFamilyTier",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::DomainFastPathTier",

		CanonicalName: "DomainFastPathTier",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::DispatchMatch::Tab::TabSnapshot::Struct",

		CanonicalName: "TabTabSnapshot",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::DispatchMatch::Tier::Routing::RouteTier::Enum",

		CanonicalName: "RoutingRouteTier",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::Editor::Secrets::Operations::SecretsWorkbench::Test::FakeProvider",

		CanonicalName: "FakeProvider",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::Extension::ExtensionInstall::Fn::InstallPlan",

		CanonicalName: "InstallPlan",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::Extension::ExtensionInstall::Signature_Plan::Plan",

		CanonicalName: "Plan",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Acquire::Contract::Guard::Struct",

		CanonicalName: "ContractGuardRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Constraint_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Table::Contract::ExtensionState::Struct",

		CanonicalName: "ContractExtensionState",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Table::Contract::Waiter::Struct",

		CanonicalName: "ContractWaiterRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Table::Reactor::Command::Grant",

		CanonicalName: "Grant",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Table::Reactor::Command::Command",

		CanonicalName: "Command",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Table::Reactor::LockReactor::Waiter",

		CanonicalName: "Waiter",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Table::Reactor::LockReactor::LockReactor",

		CanonicalName: "LockReactor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Table::Reactor::Router::RouterCommand",

		CanonicalName: "RouterCommand",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Table::Reactor::Router::RouterReactor",

		CanonicalName: "RouterReactor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::Grove::Lifecycle::Registered::Struct",

		CanonicalName: "LifecycleRegistered",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::Config::Config",

		CanonicalName: "Configuration",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_FullWord",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::Event::CompletionEvent",

		CanonicalName: "CompletionEvent",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::Event::LedgerEntry",

		CanonicalName: "LedgerEntry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::Event::LastSettlement",

		CanonicalName: "LastSettlement",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::Event::FlightView",

		CanonicalName: "FlightView",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::Event::Snapshot",

		CanonicalName: "Snapshot",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::Key::Kind",

		CanonicalName: "Kind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::Key::FlightKey",

		CanonicalName: "FlightKey",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::Metrics::Metrics",

		CanonicalName: "Metrics",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::Outcome::Stage",

		CanonicalName: "Stage",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::Outcome::Failure",

		CanonicalName: "Failure",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::Outcome::InstallGap",

		CanonicalName: "InstallGap",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Placeholder",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::Outcome::OutcomeLabel",

		CanonicalName: "OutcomeLabel",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::Outcome::Outcome",

		CanonicalName: "Outcome",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::Policy::Policy",

		CanonicalName: "Policy",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::Runtime::CancelOutcome",

		CanonicalName: "CancelOutcome",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::Runtime::CancelReport",

		CanonicalName: "CancelReport",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::Runtime::Runtime",

		CanonicalName: "Runtime",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::State::Shared_State",

		CanonicalName: "Shared_State",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::State::Flight",

		CanonicalName: "Flight",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::State::Decision",

		CanonicalName: "Decision",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::State::Coordinator",

		CanonicalName: "Coordinator",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::State::InstallProactor",

		CanonicalName: "InstallProactor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::Test::Gate",

		CanonicalName: "Gate",

		NewPath: None,

		Classification: "Test_Reviewed_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::Ticket::Ticket",

		CanonicalName: "Ticket",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::Work::Box_Future",

		CanonicalName: "Box_Future",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::Work::Prepare_Handler",

		CanonicalName: "Prepare_Handler",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::Work::Commit_Handler",

		CanonicalName: "Commit_Handler",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::Work::Work",

		CanonicalName: "Work",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::Work::Reply",

		CanonicalName: "Reply",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::Native::FileSystem::Native::Descriptor::FileOpenFd::Contract::FdTable::Struct",

		CanonicalName: "ContractFdTable",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Collection_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::Native::NativeDialog::DialogFilter::DialogFilter",

		CanonicalName: "DialogFilter",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::Native::NativeHost::Clipboard::ClipboardPNG::Chunk_View::Struct",

		CanonicalName: "ClipboardPNGChunk_View",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Info::GetSystemIdleTime::LastInputInfo",

		CanonicalName: "LastInputInfo",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Info::GetSystemIdleTime::X11::ScreenSaverInfo",

		CanonicalName: "ScreenSaverInfo",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Info::GetSystemIdleTime::X11::OpenDisplayFn",

		CanonicalName: "OpenDisplayFunction",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_FullWord",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Info::GetSystemIdleTime::X11::DefaultRootWindowFn",

		CanonicalName: "DefaultRootWindowFunction",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_FullWord",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Info::GetSystemIdleTime::X11::AllocInfoFn",

		CanonicalName: "AllocInfoFunction",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_FullWord",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Info::GetSystemIdleTime::X11::QueryInfoFn",

		CanonicalName: "QueryInfoFunction",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_FullWord",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Info::GetSystemIdleTime::X11::CloseDisplayFn",

		CanonicalName: "CloseDisplayFunction",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_FullWord",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Info::GetSystemIdleTime::X11::FreeFn",

		CanonicalName: "FreeFunction",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_FullWord",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Info::HostProbe::Thermal_State::SystemPowerStatus",

		CanonicalName: "SystemPowerStatus",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc::Proxy::Windows_Proxy_Settings::Settings",

		CanonicalName: "Settings",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc::Proxy::Windows_Proxy_Settings::Credentials",

		CanonicalName: "Credentials",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc::Proxy::Windows_Proxy_Settings::Pac_URL_Kind",

		CanonicalName: "Pac_URL_Kind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::Native::NativeHost::Power::PowerSaveBlocker::On_Battery::SystemPowerStatus",

		CanonicalName: "SystemPowerStatus",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::Native::NativeHost::Power::PowerSaveBlocker::Blocker",

		CanonicalName: "Blocker",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::Native::NativeHost::Router::Point",

		CanonicalName: "Point",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::Native::NativeHost::Shell::Open::OpenExternal::Contract::OpenerCandidate::Struct",

		CanonicalName: "ContractOpenerCandidate",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::Native::NativeHost::Shell::Open::OpenExternal::Contract::OpenerEvaluation::Struct",

		CanonicalName: "ContractOpenerEvaluation",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::Process::MCP::Registry::Struct",

		CanonicalName: "MCPRegistryRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Registry_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::SourceControl::Diagnostic::BootMarks::Contract::Pending::Type",

		CanonicalName: "ContractPendingType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Placeholder_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::SourceControl::Git::Process::Actor::Entry",

		CanonicalName: "Entry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::SourceControl::Git::Process::Actor::GitProcessActor",

		CanonicalName: "GitProcessActor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::SourceControl::Git::Process::Command::Command",

		CanonicalName: "Command",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::SourceControl::Git::Process::Event::Event",

		CanonicalName: "Event",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::SourceControl::Git::Process::Handle::Handle",

		CanonicalName: "Handle",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::SourceControl::Git::Process::Handle::Worker",

		CanonicalName: "Worker",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::SourceControl::Git::Process::Limits::Limits",

		CanonicalName: "Limits",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::SourceControl::Git::Process::Outcome::BeginOutcome",

		CanonicalName: "BeginOutcome",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::SourceControl::Git::Process::Outcome::StartedOutcome",

		CanonicalName: "StartedOutcome",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::SourceControl::Git::Process::Outcome::WorkerOutcome",

		CanonicalName: "WorkerOutcome",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::SourceControl::Git::Process::Outcome::TerminalOutcome",

		CanonicalName: "TerminalOutcome",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::SourceControl::Git::Process::Outcome::CompleteOutcome",

		CanonicalName: "CompleteOutcome",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::SourceControl::Git::Process::Outcome::CancelOutcome",

		CanonicalName: "CancelOutcome",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::SourceControl::Git::Process::Outcome::CancelTokenOutcome",

		CanonicalName: "CancelTokenOutcome",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::SourceControl::Git::Process::Outcome::ShutdownOutcome",

		CanonicalName: "ShutdownOutcome",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::SourceControl::Git::Process::Snapshot::Snapshot",

		CanonicalName: "Snapshot",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::SourceControl::Git::Process::Status::EntryState",

		CanonicalName: "EntryState",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::SourceControl::Git::Process::Status::EntryStatus",

		CanonicalName: "EntryStatus",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::SourceControl::Git::Process::Status::Metrics",

		CanonicalName: "Metrics",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::SourceControl::Git::Process::Status::LedgerKind",

		CanonicalName: "LedgerKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::SourceControl::Git::Process::Status::LedgerEntry",

		CanonicalName: "LedgerEntry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::SourceControl::Git::Process::Status::Status",

		CanonicalName: "Status",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::UserData::Update::Shared::Air::Check_Answer",

		CanonicalName: "Check_Answer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::UserData::UserDataProfiles::Registry::Struct",

		CanonicalName: "UserDataProfilesRegistryRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Registry_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::Workspace::ManagedSettings::Normalize::Contract::Encode::Enum",

		CanonicalName: "ContractEncode",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::Workspace::ManagedSettings::State::Policy::Kind::Enum",

		CanonicalName: "PolicyKindEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Library::Tables::TauriSecurity::Verify::Drift",

		CanonicalName: "Drift",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ProcessManagement::CocoonManagement::Launch::ForwardCocoonLogs::Struct",

		CanonicalName: "LaunchForwardCocoonLogs",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ProcessManagement::NodeResolver::Contract::NodeSource::Enum",

		CanonicalName: "ContractNodeSource",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ProcessManagement::NodeResolver::Contract::ResolvedNode::Struct",

		CanonicalName: "ContractResolvedNode",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ProcessManagement::ServerManagement::Lifecycle::ServerState::Struct",

		CanonicalName: "LifecycleServerState",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Route::Dimension::ExtensionHost::Enum::Enum",

		CanonicalName: "DimensionExtensionHost",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Route::Dimension::Shell::Enum::Enum",

		CanonicalName: "DimensionShell",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Route::Dimension::Transport::Enum::Enum",

		CanonicalName: "DimensionTransportEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Route::Dimension::Workbench::Enum::Enum",

		CanonicalName: "DimensionWorkbench",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Route::Record::Struct",

		CanonicalName: "RouteRecordRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::RPC::Cocoon::CocoonService::Protocol::ChannelSession::Struct",

		CanonicalName: "ProtocolChannelSession",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::RPC::Cocoon::CocoonService::Protocol::ChannelSession::RequestGuard",

		CanonicalName: "RequestGuard",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::RPC::Cocoon::CocoonService::Protocol::ChannelSession::NotificationGuard",

		CanonicalName: "NotificationGuard",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::RPC::Cocoon::CocoonService::Protocol::GenericNotification::Dispatcher::SkyEmitHandler::Type",

		CanonicalName: "DispatcherSkyEmitHandler",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::RPC::Cocoon::CocoonService::Protocol::GenericRequest::Dispatcher::Route::Enum",

		CanonicalName: "DispatcherRoute",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::RPC::Cocoon::CocoonService::Protocol::SpawnChannelReadPump::Boundary::Counters",

		CanonicalName: "Counters",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::RPC::Cocoon::CocoonService::Protocol::SpawnChannelReadPump::Boundary::BoundarySnapshot",

		CanonicalName: "BoundarySnapshot",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::RPC::Cocoon::CocoonService::Struct",

		CanonicalName: "CocoonCocoonService",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::RPC::ReactorRPC::Classify::Kind",

		CanonicalName: "Kind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::RPC::ReactorRPC::Classify::Classification",

		CanonicalName: "Classification",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::RPC::ReactorRPC::Observe::Outcome",

		CanonicalName: "Outcome",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::RPC::ReactorRPC::Observe::Registry",

		CanonicalName: "Registry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::RPC::ReactorRPC::Snapshot::DiagnosticsSnapshot",

		CanonicalName: "DiagnosticsSnapshot",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::RPC::Service::Commands::Command::Struct",

		CanonicalName: "CommandsCommandRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::RPC::Service::Commands::CommandValidation::Struct",

		CanonicalName: "CommandsCommandValidation",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::RPC::Service::Configuration::ConfigurationScope::Enum",

		CanonicalName: "ConfigurationConfigurationScopeEnumType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::RPC::Service::Configuration::ConfigurationUpdate::Struct",

		CanonicalName: "ConfigurationConfigurationUpdateRowType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::RPC::Service::Telemetry::ServiceMetrics::Struct",

		CanonicalName: "TelemetryServiceMetricsRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::RPC::Service::Telemetry::TelemetryService::Struct",

		CanonicalName: "TelemetryTelemetryService",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::RPC::Service::Telemetry::TraceSpan::Struct",

		CanonicalName: "TelemetryTraceSpan",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::RPC::Service::Terminals::Struct",

		CanonicalName: "ServiceTerminalsRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::RPC::Service::Vine::VineConnectionInfo::Struct",

		CanonicalName: "VineVineConnectionInfo",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::RPC::Service::Vine::VineServiceStatus::Enum",

		CanonicalName: "VineVineServiceStatus",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::RPC::Service::Workspace::TextDocumentInfo::Struct",

		CanonicalName: "WorkspaceTextDocumentInfoRowType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::RPC::Service::Workspace::WorkspaceFolder::Struct",

		CanonicalName: "WorkspaceWorkspaceFolderRowType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::RPC::Service::Workspace::WorkspaceService::Struct",

		CanonicalName: "WorkspaceWorkspaceService",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::RunTime::ApplicationRunTime::Struct",

		CanonicalName: "RunTimeApplicationRunTime",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::RunTime::Execute::ReactorLanes::Handle::Handle",

		CanonicalName: "Handle",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::RunTime::Execute::ReactorLanes::Lane::Enum",

		CanonicalName: "ReactorLanesLaneEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::RunTime::Lifecycle::Event::Event",

		CanonicalName: "Event",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::RunTime::Lifecycle::Flow::Flow",

		CanonicalName: "Flow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::RunTime::Lifecycle::Machine::Machine",

		CanonicalName: "Machine",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::RunTime::Lifecycle::Phase::Phase",

		CanonicalName: "Phase",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::RunTime::Lifecycle::Record::Record",

		CanonicalName: "Record",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::RunTime::Lifecycle::Refusal::Refusal",

		CanonicalName: "Refusal",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::RunTime::Lifecycle::Run::Run",

		CanonicalName: "Run",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::RunTime::Lifecycle::Snapshot::Snapshot",

		CanonicalName: "Snapshot",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::RunTime::Lifecycle::State::State",

		CanonicalName: "State",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Shim::SwallowMap::RedirectTarget::Enum",

		CanonicalName: "SwallowMapRedirectTarget",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Shim::SwallowMap::SwallowAction::Enum",

		CanonicalName: "SwallowMapSwallowAction",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Surface::Projection::OwnershipRow",

		CanonicalName: "OwnershipRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Surface::Projection::ClaimRow",

		CanonicalName: "ClaimRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Surface::Projection::Surfaces::Row",

		CanonicalName: "Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Surface::Projection::Surfaces::Handler",

		CanonicalName: "Handler",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Surface::Projection::Contract::Surface",

		CanonicalName: "Surface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Surface::Projection::Contract::Registry",

		CanonicalName: "Registry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::TileSet::Layer::Enum",

		CanonicalName: "TileSetLayerEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::TileSet::Manual::Struct",

		CanonicalName: "TileSetManual",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::TileSet::Override::Struct",

		CanonicalName: "TileSetOverride",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::TileSet::RPC::Struct",

		CanonicalName: "TileSetRPC",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::TileSet::Trait::Trait",

		CanonicalName: "MountainTileSet",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Track::Effect::CreateEffectForRequest::Commands::CommandInvocation::Struct",

		CanonicalName: "CommandsCommandInvocation",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Track::Effect::CreateEffectForRequest::Configuration::Request::ConfigurationRequest::Struct",

		CanonicalName: "RequestConfigurationRequest",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Track::Effect::CreateEffectForRequest::FileWatcher::Provider::ProviderWatch::Struct",

		CanonicalName: "ProviderProviderWatch",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Track::Effect::CreateEffectForRequest::MainThread::MainThreadEditors::SnippetContext::Struct",

		CanonicalName: "MainThreadEditorsSnippetContext",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Context_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Track::Effect::CreateEffectForRequest::MainThread::MainThreadLanguageModels::SettingsSearch::Cancellation::SettingsSearchState::Struct",

		CanonicalName: "CancellationSettingsSearchState",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Track::Effect::CreateEffectForRequest::MainThread::MainThreadServices::Support::DocumentDiff::DocumentDiffMoves::Hunk",

		CanonicalName: "Hunk",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Track::Effect::CreateEffectForRequest::MainThread::MainThreadServices::Support::DocumentDiff::DocumentDiffMoves::Candidate",

		CanonicalName: "Candidate",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Track::Effect::CreateEffectForRequest::MainThread::MainThreadServices::Support::DocumentDiff::DocumentDiffMoves::Hunks",

		CanonicalName: "Hunks",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Track::Effect::CreateEffectForRequest::MainThread::MainThreadServices::Support::DocumentDiff::DocumentDiffMoves::Build",

		CanonicalName: "Build",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Track::Effect::CreateEffectForRequest::MainThread::MainThreadServices::Support::Power::PowerNotify::SubscribeParameters::Struct",

		CanonicalName: "PowerNotifySubscribeParameters",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Track::Effect::CreateEffectForRequest::MainThread::MainThreadServices::Support::Power::PowerSnapshot::Struct",

		CanonicalName: "PowerPowerSnapshot",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Track::Effect::CreateEffectForRequest::MainThread::MainThreadServices::Support::Power::Probes::IsOnBatteryPower::SystemPowerStatus",

		CanonicalName: "SystemPowerStatus",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Track::Effect::CreateEffectForRequest::MainThread::MainThreadServices::Support::Power::Probes::SystemIdleSeconds::LastInputInfo",

		CanonicalName: "LastInputInfo",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Track::Effect::MappedEffectType::MappedEffect::Type",

		CanonicalName: "MappedEffectTypeMappedEffect",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Track::Evaluation::Enum",

		CanonicalName: "TrackEvaluation",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Track::Predicate::Enum",

		CanonicalName: "TrackPredicateEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Transport::RendererAdapter::Contract::gRPCEmitter::Type",

		CanonicalName: "ContractgRPCEmitter",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Transport::RendererAdapter::Contract::RendererTransport::Trait",

		CanonicalName: "ContractRendererTransport",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Transport::RendererAdapter::Operations::EmitOn::IntoPayload",

		CanonicalName: "IntoPayload",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Transport::RendererAdapter::Transport::gRPCRendererTransport::Struct",

		CanonicalName: "TransportgRPCRendererTransport",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Channel_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Transport::RendererAdapter::Transport::TauriRendererTransport::Struct",

		CanonicalName: "TransportTauriRendererTransport",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Channel_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Vine::Server::gRPCWeb::Service::gRPCWeb::ImplService::Response",

		CanonicalName: "Response",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Vine::Server::gRPCWeb::Service::gRPCWeb::ImplService::Error",

		CanonicalName: "Error",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Vine::Server::gRPCWeb::Service::gRPCWeb::ImplService::Future",

		CanonicalName: "Future",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Vine::Server::gRPCWeb::Service::gRPCWeb::Struct",

		CanonicalName: "ServicegRPCWeb",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Vine::Server::gRPCWeb::Service::gRPCWebBody::Struct",

		CanonicalName: "ServicegRPCWebBody",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Vine::Server::gRPCWeb::Service::gRPCWebLayer::Struct",

		CanonicalName: "ServicegRPCWebLayer",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Vine::Server::MountainVinegRPCService::CocoonSession::Struct",

		CanonicalName: "MountainVinegRPCServiceCocoonSession",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Vine::Server::MountainVinegRPCService::CocoonSession::RequestGuard",

		CanonicalName: "RequestGuard",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Vine::Server::MountainVinegRPCService::CocoonSession::NotificationGuard",

		CanonicalName: "NotificationGuard",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Vine::Server::MountainVinegRPCService::MountainVinegRPCService::Struct",

		CanonicalName: "MountainVinegRPCServiceMountainVinegRPCService",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Vine::Server::MountainVinegRPCService::SpawnCocoonChannelReadPump::Boundary::Counters",

		CanonicalName: "Counters",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Vine::Server::MountainVinegRPCService::SpawnCocoonChannelReadPump::Boundary::BoundarySnapshot",

		CanonicalName: "BoundarySnapshot",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Vine::Server::MountainVinegRPCService::VineIPCProvider::Struct",

		CanonicalName: "MountainVinegRPCServiceVineIPCProvider",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Vine::Server::RendererService::Contract::ConnectionStream::Struct",

		CanonicalName: "ContractConnectionStream",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Channel_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Vine::Server::RendererService::Contract::RendererConnection::Struct",

		CanonicalName: "ContractRendererConnection",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Channel_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Vine::Server::RendererService::Service::RendererService::Struct",

		CanonicalName: "ServiceRendererService",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Vine::Server::RendererService::Session::Admission::Outcome",

		CanonicalName: "Outcome",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Vine::Server::RendererService::Session::Admission::Struct",

		CanonicalName: "SessionAdmissionRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Vine::Server::RendererService::Session::Controller::Struct",

		CanonicalName: "SessionController",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Vine::Server::RendererService::Session::Controller::RequestGuard",

		CanonicalName: "RequestGuard",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Vine::Server::RendererService::Session::Controller::NotificationGuard",

		CanonicalName: "NotificationGuard",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Vine::Server::VineHostImpl::TauriRendererEmitter::Struct",

		CanonicalName: "VineHostImplTauriRendererEmitter",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Contract::CompareOperand::Enum",

		CanonicalName: "ContractCompareOperand",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Contract::CompareOperator::Enum",

		CanonicalName: "ContractCompareOperator",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Contract::Token::Enum",

		CanonicalName: "ContractTokenEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Contract::WhenExpression::Enum",

		CanonicalName: "ContractWhenExpression",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Parse::Parser::Struct",

		CanonicalName: "ParseParser",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::VSCode::workbench::services::languageDetection::browser::languageDetectionWorkerServiceImpl::LanguageDetectionService::getLanguageId::Resolve::Selection",

		CanonicalName: "Selection",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::VSCodeAPI::authentication::getAccounts::Struct",

		CanonicalName: "authenticationgetAccounts",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::VSCodeAPI::authentication::getSession::Struct",

		CanonicalName: "authenticationgetSession",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::VSCodeAPI::commands::executeCommand::Struct",

		CanonicalName: "commandsexecuteCommandRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::VSCodeAPI::commands::getCommands::Struct",

		CanonicalName: "commandsgetCommands",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::VSCodeAPI::debug::breakpoints::Struct",

		CanonicalName: "debugbreakpoints",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::VSCodeAPI::env::appHost::Struct",

		CanonicalName: "envappHost",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::VSCodeAPI::env::appName::Struct",

		CanonicalName: "envappName",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Semantic_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::VSCodeAPI::env::appRoot::Struct",

		CanonicalName: "envappRoot",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::VSCodeAPI::env::asExternalUri::Struct",

		CanonicalName: "asExternalURI",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::VSCodeAPI::env::isAppPortable::Struct",

		CanonicalName: "envisAppPortable",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::VSCodeAPI::env::isNewAppInstall::Struct",

		CanonicalName: "envisNewAppInstall",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::VSCodeAPI::env::language::Struct",

		CanonicalName: "envlanguage",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::VSCodeAPI::env::logLevel::Struct",

		CanonicalName: "envlogLevel",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::VSCodeAPI::env::machineId::Struct",

		CanonicalName: "machineID",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Semantic_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::VSCodeAPI::env::remoteName::Struct",

		CanonicalName: "envremoteName",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Semantic_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::VSCodeAPI::env::sessionId::Struct",

		CanonicalName: "sessionID",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Semantic_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::VSCodeAPI::env::shell::Struct",

		CanonicalName: "envshell",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::VSCodeAPI::env::uiKind::Struct",

		CanonicalName: "envuiKind",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::VSCodeAPI::env::uriScheme::Struct",

		CanonicalName: "envuriScheme",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::VSCodeAPI::extensions::all::Struct",

		CanonicalName: "extensionsall",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::VSCodeAPI::languages::setLanguageConfiguration::Struct",

		CanonicalName: "languagessetLanguageConfiguration",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::VSCodeAPI::languages::setTextDocumentLanguage::Struct",

		CanonicalName: "languagessetTextDocumentLanguage",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Semantic_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::VSCodeAPI::scm::createSourceControl::Struct",

		CanonicalName: "scmcreateSourceControl",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::VSCodeAPI::tasks::taskExecutions::Struct",

		CanonicalName: "taskstaskExecutions",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::VSCodeAPI::window::createOutputChannel::Struct",

		CanonicalName: "windowcreateOutputChannel",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Channel_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::VSCodeAPI::window::createTreeView::Struct",

		CanonicalName: "windowcreateTreeView",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::VSCodeAPI::window::createWebviewPanel::Struct",

		CanonicalName: "windowcreateWebviewPanel",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::VSCodeAPI::window::showErrorMessage::Struct",

		CanonicalName: "windowshowErrorMessage",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::VSCodeAPI::window::showInformationMessage::Struct",

		CanonicalName: "windowshowInformationMessage",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::VSCodeAPI::window::showInputBox::Struct",

		CanonicalName: "windowshowInputBox",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::VSCodeAPI::window::showNotebookDocument::Struct",

		CanonicalName: "windowshowNotebookDocument",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::VSCodeAPI::window::showOpenDialog::Struct",

		CanonicalName: "windowshowOpenDialog",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::VSCodeAPI::window::showQuickPick::Struct",

		CanonicalName: "windowshowQuickPick",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::VSCodeAPI::window::showSaveDialog::Struct",

		CanonicalName: "windowshowSaveDialog",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::VSCodeAPI::window::showTextDocument::Struct",

		CanonicalName: "windowshowTextDocument",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::VSCodeAPI::window::showWarningMessage::Struct",

		CanonicalName: "windowshowWarningMessage",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::VSCodeAPI::window::showWorkspaceFolderPick::Struct",

		CanonicalName: "windowshowWorkspaceFolderPick",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::VSCodeAPI::window::withProgress::Struct",

		CanonicalName: "windowwithProgress",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Property_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::VSCodeAPI::workspace::applyEdit::Struct",

		CanonicalName: "workspaceapplyEdit",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::VSCodeAPI::workspace::findFiles::Struct",

		CanonicalName: "workspacefindFiles",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::VSCodeAPI::workspace::getConfiguration::Struct",

		CanonicalName: "workspacegetConfiguration",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::VSCodeAPI::workspace::isTrusted::Struct",

		CanonicalName: "workspaceisTrusted",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::VSCodeAPI::workspace::name::Struct",

		CanonicalName: "workspacename",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::VSCodeAPI::workspace::openTextDocument::Struct",

		CanonicalName: "workspaceopenTextDocument",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::VSCodeAPI::workspace::rootPath::Struct",

		CanonicalName: "workspacerootPath",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::VSCodeAPI::workspace::save::Struct",

		CanonicalName: "workspacesave",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::VSCodeAPI::workspace::saveAll::Struct",

		CanonicalName: "workspacesaveAll",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::VSCodeAPI::workspace::updateWorkspaceFolders::Struct",

		CanonicalName: "workspaceupdateWorkspaceFolders",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::VSCodeAPI::workspace::workspaceFile::Struct",

		CanonicalName: "workspaceworkspaceFile",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::VSCodeAPI::workspace::workspaceFolders::Struct",

		CanonicalName: "workspaceworkspaceFolders",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Lower::CLI::Root::Struct",

		CanonicalName: "CLIRootRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Lower::CLI::Verb::Enum",

		CanonicalName: "CLIVerbEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Lower::Lowering::Contract::Context::Struct",

		CanonicalName: "ContractContextRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Context_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Lower::Model::Expression::Arithmetic::Enum",

		CanonicalName: "ExpressionArithmetic",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Lower::Model::Expression::Comparison::Enum",

		CanonicalName: "ExpressionComparison",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Lower::Model::Expression::Expression::Enum",

		CanonicalName: "ExpressionExpression",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Lower::Model::Expression::Intrinsic::Enum",

		CanonicalName: "ExpressionIntrinsic",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Lower::Model::Expression::Logic::Enum",

		CanonicalName: "ExpressionLogic",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Lower::Model::Expression::RecordField::Struct",

		CanonicalName: "ExpressionRecordField",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Field_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Lower::Model::Operation::Instruction::Enum",

		CanonicalName: "OperationInstruction",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Lower::Model::Operation::Kind::Enum",

		CanonicalName: "OperationKindEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Lower::Model::Operation::Operation::Struct",

		CanonicalName: "OperationOperationRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Lower::Model::Shape::Field::Struct",

		CanonicalName: "ShapeField",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Field_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Lower::Model::Shape::Module::Struct",

		CanonicalName: "ShapeModule",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Namespace_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Lower::Model::Shape::Parameter::Struct",

		CanonicalName: "ShapeParameter",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Field_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Lower::Model::Shape::Projection::Struct",

		CanonicalName: "ShapeProjection",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Emanation_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Lower::Model::Shape::Service::Struct",

		CanonicalName: "ShapeService",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Lower::Model::Shape::Type::Struct",

		CanonicalName: "ModelShapeRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Lower::Model::Shape::Variant::Struct",

		CanonicalName: "ShapeVariant",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Lower::Protocol::Delegation::Delegate::Struct",

		CanonicalName: "DelegationDelegate",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Lower::Protocol::Delegation::Realization::Struct",

		CanonicalName: "DelegationRealization",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Lower::Protocol::Delegation::Stat::Found::Struct::Struct",

		CanonicalName: "StatFound",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Lower::Protocol::Source::Feature::Contract::Struct::Struct",

		CanonicalName: "FeatureContract",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Lower::Protocol::Source::Feature::Read::Collector::Struct::Struct",

		CanonicalName: "ReadCollector",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Lower::Protocol::Source::Feature::Read::Located::Struct::Struct",

		CanonicalName: "ReadLocated",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Lower::Protocol::Source::FileType::Struct::Struct",

		CanonicalName: "SourceFileType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Lower::Protocol::Source::Literal::Collector::Struct::Struct",

		CanonicalName: "LiteralCollectorRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Lower::Protocol::Source::Literal::Struct::Struct",

		CanonicalName: "SourceLiteral",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Lower::Protocol::Source::Policy::Collector::Struct::Struct",

		CanonicalName: "PolicyCollectorRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Lower::Protocol::Source::Policy::Struct::Struct",

		CanonicalName: "SourcePolicy",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Constraint_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Lower::Protocol::Source::Priority::Struct::Struct",

		CanonicalName: "SourcePriorityRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Lower::Protocol::Wire::Capability::Struct::Struct",

		CanonicalName: "WireCapability",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Lower::Protocol::Wire::Codec::Found::Struct::Struct",

		CanonicalName: "CodecFoundRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Lower::Protocol::Wire::Dispatch::Collector::Struct::Struct",

		CanonicalName: "DispatchCollectorRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Lower::Protocol::Wire::Encoding::Found::Struct::Struct",

		CanonicalName: "EncodingFoundRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Lower::Protocol::Wire::Event::Collector::Struct::Struct",

		CanonicalName: "EventCollectorRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Lower::Track::Declaration::Claims::Table::Type",

		CanonicalName: "ClaimsTable",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Collection_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Lower::Track::Model::Domain::Struct",

		CanonicalName: "ModelDomain",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Domain_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Lower::Track::Model::Finding::Struct",

		CanonicalName: "ModelFinding",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Lower::Track::Model::Provider::Struct",

		CanonicalName: "ModelProvider",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Lower::Track::Model::Reachability::Struct::Struct",

		CanonicalName: "ModelReachability",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Lower::Track::Model::Record::Struct",

		CanonicalName: "ModelRecordRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Lower::Track::Model::Step::Struct",

		CanonicalName: "ModelStepRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Lower::Track::Pipeline::Emit::Struct::Struct",

		CanonicalName: "PipelineEmit",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Emanation_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Lower::Track::Predicate::Enum::Type",

		CanonicalName: "TrackPredicateType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Lower::Track::Predicate::Evaluation::Type",

		CanonicalName: "PredicateEvaluation",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Test::App::FunctionalSmoke::Repl",

		CanonicalName: "Repl",

		NewPath: None,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Test::App::FunctionalSmoke::Cdp",

		CanonicalName: "Cdp",

		NewPath: None,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Test::ChannelServer::Server::Server_Batch_Order_And_Replies::Fake_Transport",

		CanonicalName: "Fake_Transport",

		NewPath: None,

		Classification: "Test_Reviewed_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Test::FeatureGates::Support::Reactor_Table::Table",

		CanonicalName: "Table",

		NewPath: None,

		Classification: "Test_Reviewed_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Test::Repl::Support::Connection::Connection",

		CanonicalName: "Connection",

		NewPath: None,

		Classification: "Test_Reviewed_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Test::Repl::Support::Endpoint::Endpoint",

		CanonicalName: "Endpoint",

		NewPath: None,

		Classification: "Test_Reviewed_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Test::Route::Branches::Variant_Campaign_Features_And_Runtime_Paths::Case",

		CanonicalName: "Case",

		NewPath: None,

		Classification: "Test_Reviewed_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Test::RouteSmoke::Support::ChildGuard::Struct::Struct",

		CanonicalName: "SupportChildGuard",

		NewPath: None,

		Classification: "Test_RenamePropagate_Constraint_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Test::RPC_Route_Gate::Support::FixtureLookup::Struct::Struct",

		CanonicalName: "SupportFixtureLookup",

		NewPath: None,

		Classification: "Test_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::FeatureAvailability::Fallback::FallbackNoticeKind",

		CanonicalName: "FallbackNoticeKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container", "NoticeFields"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::FeatureAvailability::Report::FeatureStatusKind",

		CanonicalName: "FeatureStatusKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container", "StatusFields"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::FeatureAvailability::Report::CapabilityStatusKind",

		CanonicalName: "CapabilityStatusKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container", "CapabilityStatusFields"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::FeatureAvailability::Report::FeatureCountsKind",

		CanonicalName: "FeatureCountsKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container", "CountsFields"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::FeatureAvailability::Report::FeatureReportKind",

		CanonicalName: "FeatureReportKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container", "ReportFields"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::FeatureAvailability::Select::ProfileSelectionKind",

		CanonicalName: "ProfileSelectionKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container", "SelectionFields"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::FeatureAvailability::Report::StatusFields",

		CanonicalName: "StatusFields",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::FeatureAvailability::Report::CapabilityStatusFields",

		CanonicalName: "CapabilityStatusFields",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::FeatureAvailability::Report::CountsFields",

		CanonicalName: "CountsFields",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::FeatureAvailability::Report::ReportFields",

		CanonicalName: "ReportFields",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::FeatureAvailability::Select::SelectionFields",

		CanonicalName: "SelectionFields",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Wiring::Descriptor::NodeKind",

		CanonicalName: "NodeKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Wiring::Descriptor::EdgeKind",

		CanonicalName: "EdgeKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Wiring::Descriptor::WiringNodeKind",

		CanonicalName: "WiringNodeKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Wiring::Descriptor::WiringEdgeKind",

		CanonicalName: "WiringEdgeKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::ConfigurationState::MementoChange::Event::MementoChangeEventKind",

		CanonicalName: "MementoChangeEventKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::RPC::ReactorRPC::Snapshot::RpcDiagnosticsSnapshotKind",

		CanonicalName: "RpcDiagnosticsSnapshotKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugAdapterDescriptorFactoryRegistration::DebugAdapterDescriptorFactoryRegistrationKind",

		CanonicalName: "DebugAdapterDescriptorFactoryRegistrationKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugConfigurationProviderRegistration::DebugConfigurationProviderRegistrationKind",

		CanonicalName: "DebugConfigurationProviderRegistrationKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugAdapterDescriptorFactoryRegistration::FactoryRegistrationFields",

		CanonicalName: "FactoryRegistrationFields",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugConfigurationProviderRegistration::ProviderRegistrationFields",

		CanonicalName: "ProviderRegistrationFields",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::ConfigurationState::MementoChange::Event::EventFields",

		CanonicalName: "EventFields",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::ConfigurationState::MementoChange::Target::Enum",

		CanonicalName: "Enum",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::Keybindings::ResolvedKeybindingStamp::StampFields",

		CanonicalName: "StampFields",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugSessionEntry::SessionChannel",

		CanonicalName: "SessionChannel",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugSessionEntry::SessionEntryFields",

		CanonicalName: "SessionEntryFields",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Binary::Host::DeepLink::Parse::Target::Enum",

		CanonicalName: "Enum",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::Cancellation::State::Target::Enum",

		CanonicalName: "Enum",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::CommandRuntime::Command::Domain::Enum",

		CanonicalName: "Enum",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::CommandRuntime::Command::File::Enum",

		CanonicalName: "Enum",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::CommandRuntime::Command::Trait",

		CanonicalName: "Trait",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::CommandRuntime::Decode::DecodedValue::Enum",

		CanonicalName: "Enum",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::CommandRuntime::ExecutionContext::Struct",

		CanonicalName: "Struct",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::CommandRuntime::Proactor::Completion::Struct",

		CanonicalName: "Struct",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::CommandRuntime::Proactor::Event::Enum",

		CanonicalName: "Enum",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::CommandRuntime::Proactor::Struct",

		CanonicalName: "Struct",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::CommandRuntime::Slice::Enum",

		CanonicalName: "Enum",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::CommandRuntime::Slice::Trait",

		CanonicalName: "Trait",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::CommandRuntime::Slice::File",

		CanonicalName: "File",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::CommandRuntime::Slice::Domain",

		CanonicalName: "Domain",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::ReactorConformance::Runtime::TempDirectoryectory",

		CanonicalName: "TempDirectoryectory",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::RPC::ReactorRPC::Snapshot::DiagnosticsSnapshotFields",

		CanonicalName: "DiagnosticsSnapshotFields",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::RPC::ReactorRPC::Snapshot::DiagnosticsSnapshotQuery",

		CanonicalName: "DiagnosticsSnapshotQuery",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Wiring::Descriptor::NodeFields",

		CanonicalName: "NodeFields",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Wiring::Descriptor::NodeRow",

		CanonicalName: "NodeRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Wiring::Descriptor::EdgeFields",

		CanonicalName: "EdgeFields",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Wiring::Descriptor::EdgeRow",

		CanonicalName: "EdgeRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Protocol::Feature::Contract::Struct::Struct",

		CanonicalName: "Struct",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Protocol::Feature::Read::Collector::Struct::Struct",

		CanonicalName: "Struct",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Protocol::Feature::Read::Located::Struct::Struct",

		CanonicalName: "Struct",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Protocol::FileType::Struct::Struct",

		CanonicalName: "Struct",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Protocol::Literal::Collector::Struct::Struct",

		CanonicalName: "Struct",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Protocol::Literal::Struct::Struct",

		CanonicalName: "Struct",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Protocol::Policy::Collector::Struct::Struct",

		CanonicalName: "Struct",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Protocol::Policy::Struct::Struct",

		CanonicalName: "Struct",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Protocol::Priority::Struct::Struct",

		CanonicalName: "Struct",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::Keybindings::ResolvedKeybindingStamp::ResolvedKeybindingStampKind",

		CanonicalName: "ResolvedKeybindingStampKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container", "StampFields"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugSessionEntry::DebugSessionEntryKind",

		CanonicalName: "DebugSessionEntryKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container", "SessionEntryFields"],

		Fields: &[],
	},
];
