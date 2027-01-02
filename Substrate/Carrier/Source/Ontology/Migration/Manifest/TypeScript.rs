//! # Carrier::Ontology::Migration::Manifest::TypeScript: TypeScript/JavaScript declarations outside the core projections declaration shard
//!
//! ## Contract
//!
//! - Static authored migration rows for first-party type declarations owned by
//!   TypeScript/JavaScript declarations outside the core projections.
//! - Rows are typed `CuratedEntry` values referencing classification groups
//!   in `Classification::GROUPS`.
//!
//! ## Limits
//!
//! - Data only; registry/validation live in Registry/Validation.
use super::super::CuratedEntry;

pub static CURATED: &[CuratedEntry::Struct] = &[
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Bootstrap::Implementation::Cocoon::Hosting::Interface::HostingSelection::HostingSelection",

		CanonicalName: "HostingSelection",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Bootstrap::Implementation::Cocoon::Hosting::Type::HostingMode::Type",

		CanonicalName: "TypeHostingMode",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Bootstrap::Implementation::Cocoon::Lifecycle::Function::TerminateChild::Timer",

		CanonicalName: "Timer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Bootstrap::Implementation::Cocoon::Lifecycle::Function::WatchParent::Timer",

		CanonicalName: "Timer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Bootstrap::Implementation::Cocoon::Main::ProtocolModules",

		CanonicalName: "ProtocolModules",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Bootstrap::Implementation::Cocoon::Main::ServerExtHostModules",

		CanonicalName: "ServerExtHostModules",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Bootstrap::Implementation::Cocoon::Port::Interface::MessagePortLike::MessagePortLike",

		CanonicalName: "MessagePortLike",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Bootstrap::Implementation::Cocoon::Port::Interface::PortRunOptions::PortRunOptions",

		CanonicalName: "PortRunOptions",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Bootstrap::Implementation::Cocoon::Stdio::Function::ReadFrame::Frame",

		CanonicalName: "Frame",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Bootstrap::Implementation::Cocoon::Stdio::Interface::StdioRunOptions::StdioRunOptions",

		CanonicalName: "StdioRunOptions",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Bootstrap::Implementation::Cocoon::Worker::Entry::BrowserWorkerEntry::XMLHttpRequest",

		CanonicalName: "XMLHttpRequest",

		NewPath: None,

		Classification: "External_Reviewed_Message",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Bootstrap::Implementation::Cocoon::Worker::Entry::WorkerEntry::WorkerPort",

		CanonicalName: "WorkerPort",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Bootstrap::Implementation::Cocoon::Worker::Interface::WorkerEntrySelection::WorkerEntrySelection",

		CanonicalName: "WorkerEntrySelection",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Bootstrap::Implementation::Cocoon::Worker::Interface::WorkerRunOptions::WorkerRunOptions",

		CanonicalName: "WorkerRunOptions",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Bootstrap::Implementation::Cocoon::Worker::Type::WorkerEntryKind::Type",

		CanonicalName: "TypeWorkerEntryKind",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Configuration::Route::Interface::RelayPolicy::RelayPolicy",

		CanonicalName: "RelayPolicy",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Configuration::Route::Interface::RouteRecord::RouteRecord",

		CanonicalName: "RouteRecord",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Configuration::Route::Type::RelayTLS::Type",

		CanonicalName: "TypeRelayTLS",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Configuration::Route::Type::RelayTransport::Type",

		CanonicalName: "TypeRelayTransport",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Channel_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Configuration::Variants::Interface::HostingRow::HostingRow",

		CanonicalName: "HostingRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Configuration::Variants::Interface::TransportRow::TransportRow",

		CanonicalName: "TransportRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Configuration::Variants::Interface::VariantRow::VariantRow",

		CanonicalName: "VariantRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Configuration::Variants::Type::BuildModeName::Type",

		CanonicalName: "TypeBuildModeName",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Semantic_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Configuration::Variants::Type::ContentVariantName::Type",

		CanonicalName: "TypeContentVariantName",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Semantic_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Configuration::Variants::Type::VariantName::Type",

		CanonicalName: "TypeVariantName",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Semantic_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Debug::Server::Interface::CommandHooks::CommandHooks",

		CanonicalName: "CommandHooks",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Debug::Server::Type::LayerMode::Type",

		CanonicalName: "TypeLayerMode",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Hooks::Enabled::Type::HookName::Type",

		CanonicalName: "TypeHookName",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Semantic_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Drive::Function::Drive::Clock",

		CanonicalName: "Clock",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::EditorFlow::Contract::Interface::EditorFlowDocument::EditorFlowDocument",

		CanonicalName: "EditorFlowDocument",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::EditorFlow::Contract::Interface::EditorFlowEditor::EditorFlowEditor",

		CanonicalName: "EditorFlowEditor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::EditorFlow::Contract::Interface::EditorFlowState::EditorFlowState",

		CanonicalName: "EditorFlowState",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::EditorFlow::Contract::Interface::EditorFlowTab::EditorFlowTab",

		CanonicalName: "EditorFlowTab",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::EditorFlow::Contract::Interface::EditorFlowTabGroup::EditorFlowTabGroup",

		CanonicalName: "EditorFlowTabGroup",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Group",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::EditorFlow::Contract::Type::DocumentLifecyclePhase::Type",

		CanonicalName: "TypeDocumentLifecyclePhase",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::EditorFlow::Contract::Type::EditorLifecyclePhase::Type",

		CanonicalName: "TypeEditorLifecyclePhase",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::EditorFlow::Editor::Function::ResolveEditorIDForURI::Clock",

		CanonicalName: "Clock",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Generated::MainThreadProtocol::MainThreadOwner",

		CanonicalName: "MainThreadOwner",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Generated::MainThreadProtocol::MainThreadStockReply",

		CanonicalName: "MainThreadStockReply",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Message",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Generated::MainThreadProtocol::MainThreadMountainReply",

		CanonicalName: "MainThreadMountainReply",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Message",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Generated::MainThreadProtocol::MainThreadEventForwarding",

		CanonicalName: "MainThreadEventForwarding",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Generated::MainThreadProtocol::MainThreadSideEffect",

		CanonicalName: "MainThreadSideEffect",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Generated::MainThreadProtocol::MainThreadOrigin",

		CanonicalName: "MainThreadOrigin",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Generated::MainThreadProtocol::MainThreadRefreshRoute",

		CanonicalName: "MainThreadRefreshRoute",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Generated::MainThreadProtocol::MainThreadProviderIDOwner",

		CanonicalName: "MainThreadProviderIDOwner",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Generated::MainThreadProtocol::MainThreadGuard",

		CanonicalName: "MainThreadGuard",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Generated::MainThreadProtocol::MainThreadParameterShape",

		CanonicalName: "MainThreadParameterShape",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Generated::MainThreadProtocol::MainThreadPayloadMapping",

		CanonicalName: "MainThreadPayloadMapping",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Relation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Generated::MainThreadProtocol::MainThreadMethodRow",

		CanonicalName: "MainThreadMethodRow",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Generated::MainThreadProtocol::MainThreadRawMethodContract",

		CanonicalName: "MainThreadRawMethodContract",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Generated::MainThreadProtocol::MainThreadShapeRow",

		CanonicalName: "MainThreadShapeRow",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Generated::MainThreadProtocol::MainThreadProtocolProvenanceRecord",

		CanonicalName: "MainThreadProtocolProvenanceRecord",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Generated::MainThreadProtocol::MainThreadPooledString",

		CanonicalName: "MainThreadPooledString",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Generated::MainThreadProtocol::MainThreadMethodRowValues",

		CanonicalName: "MainThreadMethodRowValues",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Generated::MainThreadProtocol::MainThreadRawMethodContractValues",

		CanonicalName: "MainThreadRawMethodContractValues",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Generated::ReverseAdapters::ReverseAdapterRow",

		CanonicalName: "ReverseAdapterRow",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Generated::ReverseProtocol::ReverseProtocolProxyRow",

		CanonicalName: "ReverseProtocolProxyRow",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Generated::ReverseProtocol::ReverseProtocolShapeRow",

		CanonicalName: "ReverseProtocolShapeRow",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Generated::ReverseRoutes::ReverseRouteRow",

		CanonicalName: "ReverseRouteRow",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Handshake::Function::CreateHandshake::Timer",

		CanonicalName: "Timer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Handshake::Interface::Handshake::Handshake",

		CanonicalName: "Handshake",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Handshake::Interface::HandshakeHooks::HandshakeHooks",

		CanonicalName: "HandshakeHooks",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Handshake::Interface::HandshakeOptions::HandshakeOptions",

		CanonicalName: "HandshakeOptions",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Handshake::Type::Phase::Type",

		CanonicalName: "TypePhaseType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::InitData::Function::Product::BuildInitData::LandEnvironmentDescriptor",

		CanonicalName: "LandEnvironmentDescriptor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::InitData::Interface::InitDataLifecycle::InitDataLifecycle",

		CanonicalName: "InitDataLifecycle",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::InitData::Type::InitDataPhase::Type",

		CanonicalName: "TypeInitDataPhase",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Latency::Function::Measure::Clock",

		CanonicalName: "Clock",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::MainContext::Interface::Classification::Classification",

		CanonicalName: "Classification",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::MainContext::Interface::Ledger::Ledger",

		CanonicalName: "Ledger",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::MainContext::Inventory::MainContextShapeRow",

		CanonicalName: "MainContextShapeRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::MainContext::Inventory::MainContextMethodRow",

		CanonicalName: "MainContextMethodRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::MainContext::Inventory::MainContextShape",

		CanonicalName: "MainContextShape",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::MainContext::Inventory::MainContextMethod",

		CanonicalName: "MainContextMethod",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::MainContext::Type::Classifier::Type",

		CanonicalName: "TypeClassifier",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::MainContext::Type::Handler::Type",

		CanonicalName: "TypeHandlerType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::MainContext::Type::Kind::Type",

		CanonicalName: "TypeKindTypeType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::MainContext::Type::RelayHook::Type",

		CanonicalName: "TypeRelayHookType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::MainContext::Type::TelemetryHook::Type",

		CanonicalName: "TypeTelemetryHook",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Ownership::ExtHostFrameOwnership::MainThreadOwnershipDecision",

		CanonicalName: "MainThreadOwnershipDecision",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Ownership::ExtHostFrameOwnership::ValidateExtHostFrameResult",

		CanonicalName: "ValidateExtHostFrameResult",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Ownership::MainThreadEffect::MainThreadMethodRow",

		CanonicalName: "MainThreadMethodRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Ownership::MainThreadEffect::MainThreadRawMethodContract",

		CanonicalName: "MainThreadRawMethodContract",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Ownership::MainThreadEffect::MainThreadEffectKind",

		CanonicalName: "MainThreadEffectKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Ownership::MainThreadEffect::MainThreadEffectExpectation",

		CanonicalName: "MainThreadEffectExpectation",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Ownership::SurfaceDescriptorOwnership::SurfaceDescriptorRow",

		CanonicalName: "SurfaceDescriptorRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Ownership::SurfaceDescriptorOwnership::MainThreadOwner",

		CanonicalName: "MainThreadOwner",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Ownership::SurfaceDescriptorOwnership::MainThreadOwnershipOwner",

		CanonicalName: "MainThreadOwnershipOwner",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Ownership::SurfaceDescriptorOwnership::MainThreadClassification",

		CanonicalName: "MainThreadClassification",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Ownership::SurfaceDescriptorOwnership::MainThreadStockReply",

		CanonicalName: "MainThreadStockReply",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Ownership::SurfaceDescriptorOwnership::MainThreadMountainReply",

		CanonicalName: "MainThreadMountainReply",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Ownership::SurfaceDescriptorOwnership::MainThreadSideEffect",

		CanonicalName: "MainThreadSideEffect",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Ownership::SurfaceDescriptorOwnership::MainThreadEventForwarding",

		CanonicalName: "MainThreadEventForwarding",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Ownership::SurfaceDescriptorOwnership::MainThreadOrigin",

		CanonicalName: "MainThreadOrigin",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Ownership::SurfaceDescriptorOwnership::MainThreadGuard",

		CanonicalName: "MainThreadGuard",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Ownership::SurfaceDescriptorOwnership::MainThreadOwnershipDecision",

		CanonicalName: "MainThreadOwnershipDecision",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Ownership::SurfaceDescriptorOwnership::SurfaceDescriptorMeasurementRow",

		CanonicalName: "SurfaceDescriptorMeasurementRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Relay::Function::Capture::WaitForEvents::Clock",

		CanonicalName: "Clock",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Relay::Function::Capture::WaitForEvents::Timer",

		CanonicalName: "Timer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Relay::Function::Codec::EncodeResponse::RPCError",

		CanonicalName: "RPCError",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Relay::Function::Flow::Classify::FlowPlan",

		CanonicalName: "FlowPlan",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Relay::Function::Flow::CreateScheduler::Clock",

		CanonicalName: "Clock",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Relay::Function::Flow::CreateScheduler::Waiter",

		CanonicalName: "Waiter",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Relay::Function::Flow::CreateScheduler::Entry",

		CanonicalName: "Entry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Relay::Function::Flow::CreateScheduler::SchedulerSnapshot",

		CanonicalName: "SchedulerSnapshot",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Relay::Function::Flow::Interface::FlowRequest::FlowRequest",

		CanonicalName: "FlowRequest",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Relay::Function::Method::RelayParameters::MainThreadPayloadMapping",

		CanonicalName: "MainThreadPayloadMapping",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Relation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Relay::Function::Queue::CreatePendingPromise::Clock",

		CanonicalName: "Clock",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Relay::Function::Queue::CreatePendingPromise::Timer",

		CanonicalName: "Timer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Relay::Function::Transport::AcquireSession::SessionErrorListener",

		CanonicalName: "SessionErrorListener",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Relay::Function::Transport::CreateRelayFailure::RelayFailure",

		CanonicalName: "RelayFailure",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Relay::Function::Transport::SendRequest::Timer",

		CanonicalName: "Timer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Relay::Interface::DecodedRequest::DecodedRequest",

		CanonicalName: "DecodedRequest",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Relay::Interface::DecodedResponse::DecodedResponse",

		CanonicalName: "DecodedResponse",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Relay::Interface::DecorationProviderEntry::DecorationProviderEntry",

		CanonicalName: "DecorationProviderEntry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Relay::Interface::LocalCallResult::LocalCallResult",

		CanonicalName: "LocalCallResult",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Relay::Interface::RelayOptions::RelayOptions",

		CanonicalName: "RelayOptions",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Relay::Interface::TaskProviderEntry::TaskProviderEntry",

		CanonicalName: "TaskProviderEntry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Relay::Interface::URIHandlerEntry::URIHandlerEntry",

		CanonicalName: "URIHandlerEntry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Relay::Type::RelayHook::Type",

		CanonicalName: "TypeRelayHookTypeType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Relay::Type::ShowTextDocumentResolver::Type",

		CanonicalName: "TypeShowTextDocumentResolver",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reply::Function::AwaitRendererReply::Timer",

		CanonicalName: "Timer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reply::Function::AwaitRendererReply::CancellationTokenLike",

		CanonicalName: "CancellationTokenLike",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reply::Function::CreateReplyError::ReplyRoutingError",

		CanonicalName: "ReplyRoutingError",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reply::Function::DecodeRendererReply::ErrorWire",

		CanonicalName: "ErrorWire",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reply::Function::ReadExtHostFrameHeader::ExtHostFrameHeader",

		CanonicalName: "ExtHostFrameHeader",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reply::Function::ResetReplyRouting::ReplyRoutingOptions",

		CanonicalName: "ReplyRoutingOptions",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reply::Function::ResolveReplyDisposition::ReplyDisposition",

		CanonicalName: "ReplyDisposition",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reply::Function::ResolveSurfaceReplyRoute::MainThreadOwnershipDecision",

		CanonicalName: "MainThreadOwnershipDecision",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reply::Function::RouteRendererFrame::ErrorWire",

		CanonicalName: "ErrorWire",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reply::Function::RouteRendererFrame::RendererFrameExtra",

		CanonicalName: "RendererFrameExtra",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reply::Function::RouteRendererFrame::RendererFrameDecision",

		CanonicalName: "RendererFrameDecision",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reply::Interface::ExtHostRequestContext::ExtHostRequestContext",

		CanonicalName: "ExtHostRequestContext",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reply::Interface::PendingRendererReply::PendingRendererReply",

		CanonicalName: "PendingRendererReply",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reply::Interface::ReplyEnvelope::ReplySource",

		CanonicalName: "ReplySource",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reply::Interface::ReplyEnvelope::ReplyEnvelope",

		CanonicalName: "ReplyEnvelope",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reply::Interface::ReplyRoute::ReplyOwner",

		CanonicalName: "ReplyOwner",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reply::Interface::ReplyRoute::StockReplyMode",

		CanonicalName: "StockReplyMode",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reply::Interface::ReplyRoute::MountainReplyMode",

		CanonicalName: "MountainReplyMode",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reply::Interface::ReplyRoute::ReplyRoute",

		CanonicalName: "ReplyRoute",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reply::Value::ReplyState::Clock",

		CanonicalName: "Clock",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reply::Value::ReplyState::ReplyRoutingState",

		CanonicalName: "ReplyRoutingState",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reverse::Contract::Interface::LanguageFeatureRoute::LanguageFeatureRoute",

		CanonicalName: "LanguageFeatureRoute",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reverse::Contract::Interface::ReverseCancellationToken::ReverseCancellationToken",

		CanonicalName: "ReverseCancellationToken",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reverse::Contract::Interface::ReverseConfigurationMirror::ReverseConfigurationMirror",

		CanonicalName: "ReverseConfigurationMirror",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reverse::Contract::Interface::ReverseDispatcher::ReverseDispatcher",

		CanonicalName: "ReverseDispatcher",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reverse::Contract::Interface::ReverseEditorMirror::ReverseEditorMirror",

		CanonicalName: "ReverseEditorMirror",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reverse::Contract::Interface::ReverseQuickInputMirror::ReverseQuickInputMirror",

		CanonicalName: "ReverseQuickInputMirror",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reverse::Contract::Interface::ReverseQuickInputSession::ReverseQuickInputSession",

		CanonicalName: "ReverseQuickInputSession",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reverse::Contract::Interface::ReverseRegistry::ReverseRegistry",

		CanonicalName: "ReverseRegistry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reverse::Contract::Interface::ReverseRoute::ReverseRoute",

		CanonicalName: "ReverseRoute",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reverse::Contract::Interface::ReverseState::ReverseState",

		CanonicalName: "ReverseState",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reverse::Contract::Interface::ReverseTaskMirror::ReverseTaskMirror",

		CanonicalName: "ReverseTaskMirror",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reverse::Contract::Interface::ReverseTerminalMirror::ReverseTerminalMirror",

		CanonicalName: "ReverseTerminalMirror",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reverse::Contract::Interface::ReverseWebviewMirror::ReverseWebviewMirror",

		CanonicalName: "ReverseWebviewMirror",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reverse::Contract::Interface::ReverseWebviewRecord::ReverseWebviewRecord",

		CanonicalName: "ReverseWebviewRecord",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reverse::Contract::Interface::ReverseWorkspaceMirror::ReverseWorkspaceMirror",

		CanonicalName: "ReverseWorkspaceMirror",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reverse::Contract::Interface::TaskFlowProviderRef::TaskFlowProviderRef",

		CanonicalName: "TaskFlowProviderRef",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Relation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reverse::Contract::Type::ReverseTerminalPhase::Type",

		CanonicalName: "TypeReverseTerminalPhase",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reverse::Contract::Type::ReverseWorkspacePhase::Type",

		CanonicalName: "TypeReverseWorkspacePhase",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reverse::Core::Dispatch::Function::CreateGeneratedRoutes::DecodeCodec",

		CanonicalName: "DecodeCodec",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reverse::Core::Registry::Function::CreateReverseRegistry::ReverseRegistryRow",

		CanonicalName: "ReverseRegistryRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reverse::Language::Feature::Function::RetryMissingDocument::Clock",

		CanonicalName: "Clock",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reverse::SCM::History::Value::SCMHistoryMethodTable::SCMHistoryMethodRow",

		CanonicalName: "SCMHistoryMethodRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reverse::Workbench::State::WorkbenchCallbackAliases::CallbackTable",

		CanonicalName: "CallbackTable",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::ReverseDefaults::Function::WaitForExtensionHostStorageFlush::Clock",

		CanonicalName: "Clock",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::ReverseDefaults::Function::WaitForExtensionHostStorageFlush::Timer",

		CanonicalName: "Timer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::ReverseDefaults::Interface::BridgeRuntime::BridgeRuntime",

		CanonicalName: "BridgeRuntime",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::ReverseDefaults::Interface::ExtensionHostLifecycleSnapshotShape::ExtensionHostLifecycleSnapshotShape",

		CanonicalName: "ExtensionHostLifecycleSnapshotShape",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::ReverseDefaults::Interface::LifecycleCell::LifecycleCell",

		CanonicalName: "LifecycleCell",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::ReverseDefaults::Type::ExtensionHostLifecycleState::Type",

		CanonicalName: "TypeExtensionHostLifecycleState",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::RunLog::Function::CreateRunIdentity::CreateRunIdentityOptions",

		CanonicalName: "CreateRunIdentityOptions",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::RunLog::Function::InstallRunScopedExtensionHostLog::LoadModule",

		CanonicalName: "LoadModule",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Namespace",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::RunLog::Function::PrepareRunLog::CreateRunIdentityOptions",

		CanonicalName: "CreateRunIdentityOptions",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::RunLog::Function::RewriteExthostLoggerResource::RewriteOutcome",

		CanonicalName: "RewriteOutcome",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::RunLog::Interface::RunIdentity::RunIdentity",

		CanonicalName: "RunIdentity",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::RunLog::Interface::RunLogRecord::RunLogRecord",

		CanonicalName: "RunLogRecord",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::RunLog::RewriteOutcome",

		CanonicalName: "RewriteOutcome",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::RunLog::LoadModule",

		CanonicalName: "LoadModule",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Namespace",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Server::Function::ExtHost::DocumentRelayReadiness::Clock",

		CanonicalName: "Clock",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Server::Function::ExtHost::DocumentRelayReadiness::Timer",

		CanonicalName: "Timer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Server::Function::ExtHost::DocumentRelayReadiness::DocumentReadiness",

		CanonicalName: "DocumentReadiness",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Server::Function::ExtHost::DocumentRelayReadiness::RelayedDocumentDelta",

		CanonicalName: "RelayedDocumentDelta",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Server::Function::Notification::CoalesceSCMFrame::SCMRelayBatch",

		CanonicalName: "SCMRelayBatch",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Server::Function::Notification::CoalesceSCMFrame::SCMFramePlan",

		CanonicalName: "SCMFramePlan",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Server::Function::Notification::RelayNotificationToMountain::Clock",

		CanonicalName: "Clock",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Server::Function::Notification::RelayNotificationToMountain::Timer",

		CanonicalName: "Timer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Server::Interface::DecodedCancelOperation::DecodedCancelOperation",

		CanonicalName: "DecodedCancelOperation",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Server::Interface::DecodedEnvelope::DecodedEnvelope",

		CanonicalName: "DecodedEnvelope",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Server::Interface::DecodedNotification::DecodedNotification",

		CanonicalName: "DecodedNotification",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Notification",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Server::Interface::ExtHostSink::ExtHostSink",

		CanonicalName: "ExtHostSink",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Server::Interface::MountainRequestCancellationToken::MountainRequestCancellationToken",

		CanonicalName: "MountainRequestCancellationToken",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Server::Type::MountainNotificationHandler::Type",

		CanonicalName: "TypeMountainNotificationHandler",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Server::Type::MountainRequestHandler::Type",

		CanonicalName: "TypeMountainRequestHandler",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Server::Value::SCMRelayState::SCMRelayFoldedCall",

		CanonicalName: "SCMRelayFoldedCall",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Server::Value::SCMRelayState::SCMRelayBatch",

		CanonicalName: "SCMRelayBatch",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Server::Value::SCMRelayState::SCMRelaySnapshot",

		CanonicalName: "SCMRelaySnapshot",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Server::Value::SCMRelayState::SCMRelayStateShape",

		CanonicalName: "SCMRelayStateShape",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Socket::Interface::Listener::Listener",

		CanonicalName: "Listener",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Socket::Interface::TransportSelection::TransportSelection",

		CanonicalName: "TransportSelection",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Socket::Type::SocketSelection::Type",

		CanonicalName: "TypeSocketSelection",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Tiles::Interface::Tile::Tile",

		CanonicalName: "Tile",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Tiles::Type::Kind::Type",

		CanonicalName: "TypeKindTypeType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Validation::CreateFrameQuarantine::FrameQuarantineCollectorOption",

		CanonicalName: "FrameQuarantineCollectorOption",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Validation::FrameDiagnostic::FrameDiagnosticCode",

		CanonicalName: "FrameDiagnosticCode",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Validation::FrameDiagnostic::FrameDiagnostic",

		CanonicalName: "FrameDiagnostic",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Validation::FrameLimit::FrameLimit",

		CanonicalName: "FrameLimit",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Validation::FrameQuarantineRecord::FrameQuarantineRecord",

		CanonicalName: "FrameQuarantineRecord",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Validation::FrameQuarantineRecord::FrameQuarantineOption",

		CanonicalName: "FrameQuarantineOption",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Validation::FrameQuarantineRecord::FrameQuarantineSnapshot",

		CanonicalName: "FrameQuarantineSnapshot",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Validation::FrameQuarantineRecord::FrameQuarantine",

		CanonicalName: "FrameQuarantine",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Validation::ValidatedExtHostFrame::ValidatedRequestFrame",

		CanonicalName: "ValidatedRequestFrame",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Validation::ValidatedExtHostFrame::ValidatedEmptyFrame",

		CanonicalName: "ValidatedEmptyFrame",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Validation::ValidatedExtHostFrame::ValidatedReplyOKVSBufferFrame",

		CanonicalName: "ValidatedReplyOKVSBufferFrame",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Validation::ValidatedExtHostFrame::ValidatedReplyOKJSONFrame",

		CanonicalName: "ValidatedReplyOKJSONFrame",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Validation::ValidatedExtHostFrame::ValidatedReplyOKJSONWithBuffersFrame",

		CanonicalName: "ValidatedReplyOKJSONWithBuffersFrame",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Validation::ValidatedExtHostFrame::ValidatedReplyErrErrorFrame",

		CanonicalName: "ValidatedReplyErrorErrorFrame",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Message_FullWord",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Validation::ValidatedExtHostFrame::ValidatedExtHostFrame",

		CanonicalName: "ValidatedExtHostFrame",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Validation::ValidateExtHostFrame::ValidateExtHostFrameResult",

		CanonicalName: "ValidateExtHostFrameResult",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Validation::ValidateExtHostFrame::ParsedJSON",

		CanonicalName: "ParsedJSON",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Validation::ValidateExtHostFrame::MethodResult",

		CanonicalName: "MethodResult",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Validation::ValidateExtHostFrame::ReadStringResult",

		CanonicalName: "ReadStringResult",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Protocol::Validation::ValidateExtHostFrame::ReadBufferResult",

		CanonicalName: "ReadBufferResult",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Telemetry::Configuration::Type::Configuration::Type",

		CanonicalName: "TypeConfigurationType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Telemetry::OTLPBridge::Function::CaptureSpan::Timer",

		CanonicalName: "Timer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Telemetry::OTLPBridge::Function::CaptureSpan::PendingSpan",

		CanonicalName: "PendingSpan",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Telemetry::OTLPBridge::Type::SpanAttributes::Type",

		CanonicalName: "TypeSpanAttributes",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Source::Utility::Land::Fix::Log::LogLevel",

		CanonicalName: "LogLevel",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Test::DropFileData.test::FakeVSBuffer",

		CanonicalName: "FakeVSBuffer",

		NewPath: Some("Element/Cocoon/Test/DropFileData/Function/DecodeDropFileData.ts"),

		Classification: "Test_Reviewed_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Test::Fixtures::Rest::vs::base::common::buffer::VSBuffer",

		CanonicalName: "VSBuffer",

		NewPath: None,

		Classification: "Test_Reviewed_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Test::Fixtures::Rest::vs::base::parts::ipc::common::ipc.net::BufferedEmitter",

		CanonicalName: "BufferedEmitter",

		NewPath: None,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Test::Fixtures::Rest::vs::base::parts::ipc::common::ipc.net::PersistentProtocol",

		CanonicalName: "PersistentProtocol",

		NewPath: None,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Test::Fixtures::Rest::vs::base::parts::ipc::node::ipc.net::NodeSocket",

		CanonicalName: "NodeSocket",

		NewPath: None,

		Classification: "Test_Reviewed_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Test::Fixtures::Rest::vs::workbench::services::extensions::common::rpcProtocol::RPCProtocol",

		CanonicalName: "RPCProtocol",

		NewPath: None,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Test::Latency.test::LiveServer",

		CanonicalName: "LiveServer",

		NewPath: Some("Element/Cocoon/Test/Latency/Interface/LiveServer.ts"),

		Classification: "Test_Reviewed_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Test::Markers.test::Call",

		CanonicalName: "Call",

		NewPath: None,

		Classification: "Test_Reviewed_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Test::MeasureOwnershipRouting.test::CapturedSink",

		CanonicalName: "CapturedSink",

		NewPath: None,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Test::Protocol::ReactorProtocolParity.test::Row",

		CanonicalName: "Row",

		NewPath: None,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Test::Protocol::ReactorProtocolParity.test::ManifestEntry",

		CanonicalName: "ManifestEntry",

		NewPath: None,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Test::Protocol::ReverseAudit.test::AuditedRoute",

		CanonicalName: "AuditedRoute",

		NewPath: None,

		Classification: "Test_Reviewed_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Test::Protocol::ReverseAudit.test::CallerEvidence",

		CanonicalName: "CallerEvidence",

		NewPath: None,

		Classification: "Test_Reviewed_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Test::Protocol::ReverseAudit.test::DynamicSender",

		CanonicalName: "DynamicSender",

		NewPath: None,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Test::Protocol::ReverseAudit.test::RustCall",

		CanonicalName: "RustCall",

		NewPath: None,

		Classification: "Test_Reviewed_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Test::Protocol::ReverseAudit.test::ResolvedMethod",

		CanonicalName: "ResolvedMethod",

		NewPath: None,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Test::Protocol::ReverseRegistry.test::Row",

		CanonicalName: "Row",

		NewPath: None,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Test::Protocol::ReverseRoutes.test::Row",

		CanonicalName: "Row",

		NewPath: None,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Test::Protocol::ReverseRoutes.test::LiveRoute",

		CanonicalName: "LiveRoute",

		NewPath: None,

		Classification: "Test_Reviewed_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Test::Protocol::ValidateExtHostFrame.test::FrameLimit",

		CanonicalName: "FrameLimit",

		NewPath: None,

		Classification: "Test_Reviewed_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Test::Protocol::ValidateExtHostFrame.test::ValidateExtHostFrameResult",

		CanonicalName: "ValidateExtHostFrameResult",

		NewPath: None,

		Classification: "Test_Reviewed_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Test::Protocol::ValidateExtHostFrame.test::MixedArgument",

		CanonicalName: "MixedArgument",

		NewPath: None,

		Classification: "Test_Reviewed_Field",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Test::RelayIntegration.test::Captured",

		CanonicalName: "Captured",

		NewPath: None,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Test::RelayIntegration.test::LiveServer",

		CanonicalName: "LiveServer",

		NewPath: None,

		Classification: "Test_Reviewed_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Test::Reverse.test::Call",

		CanonicalName: "Call",

		NewPath: None,

		Classification: "Test_Reviewed_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Test::Reverse.test::Case",

		CanonicalName: "Case",

		NewPath: None,

		Classification: "Test_Reviewed_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Test::ReverseDefaults.test::Call",

		CanonicalName: "Call",

		NewPath: None,

		Classification: "Test_Reviewed_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Test::RunLog.test::FakeExtHostLoggerService",

		CanonicalName: "FakeExtHostLoggerService",

		NewPath: None,

		Classification: "Test_Reviewed_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cocoon::Test::URIPathConsolidation.test::Call",

		CanonicalName: "Call",

		NewPath: None,

		Classification: "Test_Reviewed_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::astro.config::BundledVariant",

		CanonicalName: "BundledVariant",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::env.d::ImportMetaEnv",

		CanonicalName: "ImportMetaEnv",

		NewPath: None,

		Classification: "External_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::env.d::TauriWindow",

		CanonicalName: "TauriWindow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::env.d::Window",

		CanonicalName: "Window",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::CSP::Type::ContentSecurityPolicyDirective::ContentSecurityPolicyDirective",

		CanonicalName: "ContentSecurityPolicyDirective",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::CSP::Type::ContentSecurityPolicyTable::ContentSecurityPolicyTable",

		CanonicalName: "ContentSecurityPolicyTable",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Generated::SkyChannels::SkyChannelName",

		CanonicalName: "SkyChannelName",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Generated::SkyChannels::SkyChannelRow",

		CanonicalName: "SkyChannelRow",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Polyfill::Host::Type::HostInvokeFn::HostInvokeFn",

		CanonicalName: "HostInvokeFunction",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_FullWord",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Polyfill::Tauri::Function::TauriInvoke::InvokeFn",

		CanonicalName: "InvokeFunction",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_FullWord",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::RestBundle::Function::ReadRestBundle::RestBundleManifest",

		CanonicalName: "RestBundleManifest",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Group",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::RestBundle::Type::RuntimeInfo::RestBundleRuntimeInfo",

		CanonicalName: "RestBundleRuntimeInfo",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::RestBundle::Type::State::RestBundleState",

		CanonicalName: "RestBundleState",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::BuildOpenArg::ServicesProbe",

		CanonicalName: "ServicesProbe",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::CelDispatchTracking::Invoke",

		CanonicalName: "Invoke",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Correlation::Type::Cancellation::Cancellation",

		CanonicalName: "Cancellation",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Correlation::Type::CancellationTokenLike::CancellationTokenLike",

		CanonicalName: "CancellationTokenLike",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Correlation::Type::InvokeFn::InvokeFn",

		CanonicalName: "InvokeFunction",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_FullWord",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Correlation::Type::InvokeLike::InvokeLike",

		CanonicalName: "InvokeLike",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Function::InstallSkyBridge::Timer",

		CanonicalName: "Timer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Function::InstallSkyBridge::CelStatusbarEntryAccessor",

		CanonicalName: "CelStatusbarEntryAccessor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Function::InstallSkyBridge::CelStatusbarService",

		CanonicalName: "CelStatusbarService",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Function::InstallSkyBridge::CelCommandService",

		CanonicalName: "CelCommandService",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Function::InstallSkyBridge::CelCommandRegistry",

		CanonicalName: "CelCommandRegistry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Function::InstallSkyBridge::CelSearchService",

		CanonicalName: "CelSearchService",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Function::InstallSkyBridge::CelTreeView",

		CanonicalName: "CelTreeView",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Function::InstallSkyBridge::CelURICtor",

		CanonicalName: "CelURICtor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Function::InstallSkyBridge::CelURI",

		CanonicalName: "CelURI",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Function::InstallSkyBridge::CelOutputChannel",

		CanonicalName: "CelOutputChannel",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Function::InstallSkyBridge::CelOutputService",

		CanonicalName: "CelOutputService",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Function::InstallSkyBridge::CelOutputChannelDescriptor",

		CanonicalName: "CelOutputChannelDescriptor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Function::InstallSkyBridge::CelOutputChannelRegistry",

		CanonicalName: "CelOutputChannelRegistry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Function::InstallSkyBridge::CelViewsService",

		CanonicalName: "CelViewsService",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Function::InstallSkyBridge::CelDecorationsService",

		CanonicalName: "CelDecorationsService",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Function::InstallSkyBridge::CelServices",

		CanonicalName: "CelServices",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Function::InstallSkyBridge::CelTreeViewOptions",

		CanonicalName: "CelTreeViewOptions",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Function::InstallSkyBridge::CelTreeViewDragAndDropController",

		CanonicalName: "CelTreeViewDragAndDropController",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Function::RendererBridgeKind::RendererBridgeKind",

		CanonicalName: "RendererBridgeKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Function::RendererBridgeKind::TransportSelectionLike",

		CanonicalName: "TransportSelectionLike",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Function::SelectRendererBridge::Route",

		CanonicalName: "Route",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Function::RendererBridgeKind",

		CanonicalName: "RendererBridgeKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Function::TransportSelectionLike",

		CanonicalName: "TransportSelectionLike",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallAccessibility::AccessibilityDependencies",

		CanonicalName: "AccessibilityDependencies",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallBootMarks::BootMark",

		CanonicalName: "BootMark",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallCommands::Invoke",

		CanonicalName: "Invoke",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallCommands::ResolveUIRequest",

		CanonicalName: "ResolveUIRequest",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallCommands::CommandsService",

		CanonicalName: "CommandsService",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallCommands::CommandRegistry",

		CanonicalName: "CommandRegistry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallCommands::ServicesProbe",

		CanonicalName: "ServicesProbe",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallComments::StructuredBridgeError",

		CanonicalName: "StructuredBridgeError",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallComments::CommentServiceLike",

		CanonicalName: "CommentServiceLike",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallComments::CommentControllerMirror",

		CanonicalName: "CommentControllerMirror",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallComments::CommentingRangesCacheEntry",

		CanonicalName: "CommentingRangesCacheEntry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallComments::CommentingRangesSnapshot",

		CanonicalName: "CommentingRangesSnapshot",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallDeadChannelListeners::ServicesProbe",

		CanonicalName: "ServicesProbe",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallDebug::BreakpointRecord",

		CanonicalName: "BreakpointRecord",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallEditorAndOutput::OutputShowDTO",

		CanonicalName: "OutputShowDTO",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallEditorAndOutput::Invoke",

		CanonicalName: "Invoke",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallEditorAndOutput::ResolveUIRequest",

		CanonicalName: "ResolveUIRequest",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallEditorAndOutput::Workbench",

		CanonicalName: "Workbench",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallEditorAndOutput::TextEntry",

		CanonicalName: "TextEntry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallEditorAndOutput::WorkspaceOperation",

		CanonicalName: "WorkspaceOperation",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallEditorOperations::Debounce",

		CanonicalName: "Debounce",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallEditorOperations::Timer",

		CanonicalName: "Timer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallFanOut::Handler",

		CanonicalName: "Handler",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallFanOut::Tracking",

		CanonicalName: "Tracking",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallIconThemes::ThemeContribution",

		CanonicalName: "ThemeContribution",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallIconThemes::ThemeRow",

		CanonicalName: "ThemeRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallIconThemes::ReadyServices",

		CanonicalName: "ReadyServices",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallLanguageFeatures::SkyLanguageFeatureRegistryKey",

		CanonicalName: "SkyLanguageFeatureRegistryKey",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallLanguageFeatures::SemanticTokenPhase",

		CanonicalName: "SemanticTokenPhase",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallLanguageFeatures::SemanticTokenState",

		CanonicalName: "SemanticTokenState",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallLanguageTokenization::ResolveUIRequest",

		CanonicalName: "ResolveUIRequest",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallNotebooks::NotebookModelBinding",

		CanonicalName: "NotebookModelBinding",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Link",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallProgressTerminalWorkSpace::ExecResult",

		CanonicalName: "ExecResult",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallProgressTerminalWorkSpace::Workbench",

		CanonicalName: "Workbench",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallProgressTerminalWorkSpace::TerminalInstanceLike",

		CanonicalName: "TerminalInstanceLike",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallProgressTerminalWorkSpace::TerminalChildProcessLike",

		CanonicalName: "TerminalChildProcessLike",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallProgressTerminalWorkSpace::TerminalServiceLike",

		CanonicalName: "TerminalServiceLike",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallProgressTerminalWorkSpace::TerminalLinkProviderServiceLike",

		CanonicalName: "TerminalLinkProviderServiceLike",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallProgressTerminalWorkSpace::TerminalCompletionServiceLike",

		CanonicalName: "TerminalCompletionServiceLike",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallProgressTerminalWorkSpace::TerminalQuickFixServiceLike",

		CanonicalName: "TerminalQuickFixServiceLike",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallProgressTerminalWorkSpace::TerminalProfileServiceLike",

		CanonicalName: "TerminalProfileServiceLike",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallProgressTerminalWorkSpace::CancellableProgressEntry",

		CanonicalName: "CancellableProgressEntry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallProgressTerminalWorkSpace::TerminalProviderPhase",

		CanonicalName: "TerminalProviderPhase",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallStatusbar::Timer",

		CanonicalName: "Timer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallStatusbar::StatusbarEntry",

		CanonicalName: "StatusbarEntry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallStatusbar::StatusbarAccessor",

		CanonicalName: "StatusbarAccessor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallStatusbar::StatusbarService",

		CanonicalName: "StatusbarService",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallStatusbar::ServicesProbe",

		CanonicalName: "ServicesProbe",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallTasksAndDecorations::Timer",

		CanonicalName: "Timer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallTasksAndDecorations::PendingDecoration",

		CanonicalName: "PendingDecoration",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallTaskService::ServicesBag",

		CanonicalName: "ServicesBag",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallTaskService::TaskStart",

		CanonicalName: "TaskStart",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallTaskService::TaskLifecycleState",

		CanonicalName: "TaskLifecycleState",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallTests::CancellationTokenLike",

		CanonicalName: "CancellationTokenLike",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallTests::Handler",

		CanonicalName: "Handler",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallTests::RevivedRange",

		CanonicalName: "RevivedRange",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallTreeView::Interface::CelTreeViewDescriptor::CelTreeViewDescriptor",

		CanonicalName: "CelTreeViewDescriptor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallTreeView::Type::CelServices::CelServices",

		CanonicalName: "CelServices",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallUIRequests::InputBoxOptionsLike",

		CanonicalName: "InputBoxOptionsLike",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallUIRequests::ShowSession",

		CanonicalName: "ShowSession",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallUIRequests::InputRequest",

		CanonicalName: "InputRequest",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallUIRequests::LiveSession",

		CanonicalName: "LiveSession",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallWebView::Timer",

		CanonicalName: "Timer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallWebView::PendingWebViewCreate",

		CanonicalName: "PendingWebViewCreate",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Interface::gRPCRendererClient::gRPCRendererClient",

		CanonicalName: "gRPCRendererClient",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Interface::RendererBridge::RendererBridge",

		CanonicalName: "RendererBridge",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Notification::Timer",

		CanonicalName: "Timer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Notification",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Notification::NotificationSource",

		CanonicalName: "NotificationSource",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Notification::NotificationAction",

		CanonicalName: "NotificationAction",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Notification::NotificationMessage",

		CanonicalName: "NotificationMessage",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Notification::DialogButton",

		CanonicalName: "DialogButton",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Notification",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Notification::DialogPromptOptions",

		CanonicalName: "DialogPromptOptions",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Notification::NotifyAction",

		CanonicalName: "NotifyAction",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Notification::NotifyOptions",

		CanonicalName: "NotifyOptions",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Notification::NotifyResult",

		CanonicalName: "NotifyResult",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Notification::ToastWorkbench",

		CanonicalName: "ToastWorkbench",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Notification",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Notification::ResolveUIRequest",

		CanonicalName: "ResolveUIRequest",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Notification::ShowNotification",

		CanonicalName: "ShowNotification",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Notification",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Progress::DiagnosticEventCode",

		CanonicalName: "DiagnosticEventCode",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Progress::ProgressLocation",

		CanonicalName: "ProgressLocation",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Progress::NativeProgressEntry",

		CanonicalName: "NativeProgressEntry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Relay::Type::Handler::Handler",

		CanonicalName: "Handler",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::ReplayEvents::Invoke",

		CanonicalName: "Invoke",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::ReplayEvents::ReplaySummary",

		CanonicalName: "ReplaySummary",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::ServiceReadiness::Clock",

		CanonicalName: "Clock",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::ServiceReadiness::Timer",

		CanonicalName: "Timer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::ServiceReadiness::ReadyEventTarget",

		CanonicalName: "ReadyEventTarget",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::ServiceReadiness::GateApply",

		CanonicalName: "GateApply",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::ServiceReadiness::QueueOverflow",

		CanonicalName: "QueueOverflow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::ServiceReadiness::ServiceGateStats",

		CanonicalName: "ServiceGateStats",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::ServiceReadiness::ServiceGateOptions",

		CanonicalName: "ServiceGateOptions",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::ServiceReadiness::ServiceGate",

		CanonicalName: "ServiceGate",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::ServiceReadiness::WaitForServicesOptions",

		CanonicalName: "WaitForServicesOptions",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::ServiceReadiness::KeyedRetryQueueOptions",

		CanonicalName: "KeyedRetryQueueOptions",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::ServiceReadiness::KeyedRetryQueueStats",

		CanonicalName: "KeyedRetryQueueStats",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::ServiceReadiness::KeyedRetryQueue",

		CanonicalName: "KeyedRetryQueue",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::ServiceReadiness::OnServicesReadyOptions",

		CanonicalName: "OnServicesReadyOptions",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelServicesProbe",

		CanonicalName: "CelServicesProbe",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelTextFileServiceLike",

		CanonicalName: "CelTextFileServiceLike",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelFileDialogServiceLike",

		CanonicalName: "CelFileDialogServiceLike",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelDialogServiceLike",

		CanonicalName: "CelDialogServiceLike",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelStatusbarEntryAccessor",

		CanonicalName: "CelStatusbarEntryAccessor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelStatusbarServiceLike",

		CanonicalName: "CelStatusbarServiceLike",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelCommandServiceLike",

		CanonicalName: "CelCommandServiceLike",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelCommandRegistryLike",

		CanonicalName: "CelCommandRegistryLike",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelQuickDiffServiceLike",

		CanonicalName: "CelQuickDiffServiceLike",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelQuickDiffRegistration",

		CanonicalName: "CelQuickDiffRegistration",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelQuickDiffProviderRegistration",

		CanonicalName: "CelQuickDiffProviderRegistration",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelSearchServiceLike",

		CanonicalName: "CelSearchServiceLike",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelOutputChannelLike",

		CanonicalName: "CelOutputChannelLike",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelOutputServiceLike",

		CanonicalName: "CelOutputServiceLike",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelOutputChannelRegistryLike",

		CanonicalName: "CelOutputChannelRegistryLike",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelViewsServiceLike",

		CanonicalName: "CelViewsServiceLike",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelDecorationsServiceLike",

		CanonicalName: "CelDecorationsServiceLike",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelEditorServiceLike",

		CanonicalName: "CelEditorServiceLike",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelEditorGroupsServiceLike",

		CanonicalName: "CelEditorGroupsServiceLike",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelEditorGroupLike",

		CanonicalName: "CelEditorGroupLike",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelLanguageFeatureRegistryLike",

		CanonicalName: "CelLanguageFeatureRegistryLike",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelWorkspaceSymbolProviderRegistryLike",

		CanonicalName: "CelWorkspaceSymbolProviderRegistryLike",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelLanguageFeaturesServiceLike",

		CanonicalName: "CelLanguageFeaturesServiceLike",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelTreeViewDragAndDropControllerLike",

		CanonicalName: "CelTreeViewDragAndDropControllerLike",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelTreeViewLike",

		CanonicalName: "CelTreeViewLike",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelURICtorLike",

		CanonicalName: "CelURICtorLike",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::InputBoxLike",

		CanonicalName: "InputBoxLike",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::QuickPickItemLike",

		CanonicalName: "QuickPickItemLike",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::QuickPickLike",

		CanonicalName: "QuickPickLike",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::QuickInputButtonLike",

		CanonicalName: "QuickInputButtonLike",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::InputBoxOptions",

		CanonicalName: "InputBoxOptions",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::QuickPickOptions",

		CanonicalName: "QuickPickOptions",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::MessageActionPayload",

		CanonicalName: "MessageActionPayload",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::ShowMessageRequest",

		CanonicalName: "ShowMessageRequest",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelTerminalLinkProviderServiceLike",

		CanonicalName: "CelTerminalLinkProviderServiceLike",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelTerminalCompletionServiceLike",

		CanonicalName: "CelTerminalCompletionServiceLike",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelTerminalQuickFixServiceLike",

		CanonicalName: "CelTerminalQuickFixServiceLike",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelTerminalProfileServiceLike",

		CanonicalName: "CelTerminalProfileServiceLike",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelNotebookServiceLike",

		CanonicalName: "CelNotebookServiceLike",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelNotebookEditorServiceLike",

		CanonicalName: "CelNotebookEditorServiceLike",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelNotebookEditorWidgetLike",

		CanonicalName: "CelNotebookEditorWidgetLike",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelNotebookEditorModelResolverServiceLike",

		CanonicalName: "CelNotebookEditorModelResolverServiceLike",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelNotebookRendererMessagingServiceLike",

		CanonicalName: "CelNotebookRendererMessagingServiceLike",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelNotebookKernelLike",

		CanonicalName: "CelNotebookKernelLike",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelNotebookKernelServiceLike",

		CanonicalName: "CelNotebookKernelServiceLike",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelWebviewServiceLike",

		CanonicalName: "CelWebviewServiceLike",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelWebviewElementLike",

		CanonicalName: "CelWebviewElementLike",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelCommentServiceLike",

		CanonicalName: "CelCommentServiceLike",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.Registry::CelServiceKeyName",

		CanonicalName: "CelServiceKeyName",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.Table::CelServiceEntry",

		CanonicalName: "CelServiceEntry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::StructuredError::StructuredCoverageReport",

		CanonicalName: "StructuredCoverageReport",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::StructuredError::StructuredBridgeError",

		CanonicalName: "StructuredBridgeError",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::SurfaceDescriptorBridge::SurfaceDescriptorRow",

		CanonicalName: "SurfaceDescriptorRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::SurfaceDescriptorBridge::DescriptorBridge",

		CanonicalName: "DescriptorBridge",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Type::RendererBridgeInvoke::RendererBridgeInvoke",

		CanonicalName: "RendererBridgeInvoke",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Type::RendererBridgeListen::RendererBridgeListen",

		CanonicalName: "RendererBridgeListen",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::StructuredBridgeError",

		CanonicalName: "StructuredBridgeError",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::StructuredCoverageReport",

		CanonicalName: "StructuredCoverageReport",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::SmokeTest::Auto::Diagnose::Input::InputDiagnostic",

		CanonicalName: "InputDiagnostic",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::SmokeTest::Run::Command::Catalog::Smoke::Test::CommandCatalogEntry",

		CanonicalName: "CommandCatalogEntry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::SmokeTest::Run::Command::Catalog::Smoke::Test::CommandCatalogModule",

		CanonicalName: "CommandCatalogModule",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Namespace",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::SmokeTest::Run::Command::Catalog::Smoke::Test::CommandHostShape",

		CanonicalName: "CommandHostShape",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Function::SmokeTest::Run::Command::Catalog::Smoke::Test::SmokeTestSummary",

		CanonicalName: "SmokeTestSummary",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::Asset::Themes::ThemeRow",

		CanonicalName: "ThemeRow",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::Asset::Themes::ThemeRowValues",

		CanonicalName: "ThemeRowValues",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::Bridge::SkyBridgeAdapters::Diagnostics::SkyDiagnosticsChanged",

		CanonicalName: "SkyDiagnosticsChanged",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::Bridge::SkyBridgeAdapters::LanguageFeatures::SkyLanguageFeatureRegistryKey",

		CanonicalName: "SkyLanguageFeatureRegistryKey",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::Bridge::SkyBridgeAdapters::LanguageFeatures::SkyLanguageFeatureProviderRow",

		CanonicalName: "SkyLanguageFeatureProviderRow",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::Bridge::SkyBridgeAdapters::LanguageFeatures::SkyLanguageFeatureProviderRowValues",

		CanonicalName: "SkyLanguageFeatureProviderRowValues",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::Bridge::SkyBridgeAdapters::MethodRows::SkyBridgeMethodRowValues",

		CanonicalName: "SkyBridgeMethodRowValues",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::Bridge::SkyBridgeAdapters::Shared::SkyBridgeOwner",

		CanonicalName: "SkyBridgeOwner",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::Bridge::SkyBridgeAdapters::Shared::SkyBridgeOrigin",

		CanonicalName: "SkyBridgeOrigin",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::Bridge::SkyBridgeAdapters::Shared::SkyBridgeGuard",

		CanonicalName: "SkyBridgeGuard",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::Bridge::SkyBridgeAdapters::Shared::SkyBridgeParameter",

		CanonicalName: "SkyBridgeParameter",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Field",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::Bridge::SkyBridgeAdapters::Shared::SkyBridgeMethodRow",

		CanonicalName: "SkyBridgeMethodRow",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::Bridge::SkyBridgeAdapters::Shared::SkyBridgeChannelRow",

		CanonicalName: "SkyBridgeChannelRow",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::Bridge::SkyBridgeAdapters::Shared::SkyBridgeAdaptersProvenanceRecord",

		CanonicalName: "SkyBridgeAdaptersProvenanceRecord",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::Bridge::SkyBridgeAdapters::Shared::SkyBridgeHandleMap",

		CanonicalName: "SkyBridgeHandleMap",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Authentication.d::Account_AuthenticationAccount_Struct",

		CanonicalName: "Account_AuthenticationAccount_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Authentication.d::Account_AuthenticationProviderOptions_Struct",

		CanonicalName: "Account_AuthenticationProviderOptions_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Authentication.d::Session_AuthenticationSession_Struct",

		CanonicalName: "Session_AuthenticationSession_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Authentication.d::Session_AuthenticationSessionOptions_Struct",

		CanonicalName: "Session_AuthenticationSessionOptions_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Authentication.d::Session_AuthenticationSessionChangeEvent_Struct",

		CanonicalName: "Session_AuthenticationSessionChangeEvent_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Chat.d::Session_ChatSessionStatus_Enum",

		CanonicalName: "Session_ChatSessionStatus_Enum",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Chat.d::Session_ChatCopyKind_Enum",

		CanonicalName: "Session_ChatCopyKind_Enum",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Chat.d::Session_ChatParticipant_Struct",

		CanonicalName: "Session_ChatParticipant_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Chat.d::Session_ChatSessionItem_Struct",

		CanonicalName: "Session_ChatSessionItem_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Chat.d::Session_ChatSession_Struct",

		CanonicalName: "Session_ChatSession_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Chat.d::Session_ChatRequest_Struct",

		CanonicalName: "Session_ChatRequest_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Chat.d::Session_ChatResponse_Struct",

		CanonicalName: "Session_ChatResponse_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Chat.d::Session_ChatDebugEvent_Struct",

		CanonicalName: "Session_ChatDebugEvent_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Chat.d::Resource_ChatResource_Struct",

		CanonicalName: "Resource_ChatResource_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Chat.d::Resource_ChatCustomAgent_Struct",

		CanonicalName: "Resource_ChatCustomAgent_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Chat.d::Resource_ChatInstruction_Struct",

		CanonicalName: "Resource_ChatInstruction_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Chat.d::Resource_ChatSkill_Struct",

		CanonicalName: "Resource_ChatSkill_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Chat.d::Resource_ChatSlashCommand_Struct",

		CanonicalName: "Resource_ChatSlashCommand_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Chat.d::Resource_ChatHook_Struct",

		CanonicalName: "Resource_ChatHook_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Chat.d::Resource_ChatPlugin_Struct",

		CanonicalName: "Resource_ChatPlugin_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Chat.d::Resource_ChatStatusItem_Struct",

		CanonicalName: "Resource_ChatStatusItem_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Chat.d::Quota_ChatQuotaSnapshot_Struct",

		CanonicalName: "Quota_ChatQuotaSnapshot_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Chat.d::Quota_ChatRateLimitSnapshot_Struct",

		CanonicalName: "Quota_ChatRateLimitSnapshot_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Chat.d::Quota_ChatQuotaSnapshots_Struct",

		CanonicalName: "Quota_ChatQuotaSnapshots_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Chat.d::Quota_RemoteAgentHost_Struct",

		CanonicalName: "Quota_RemoteAgentHost_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Chat.d::Quota_ChatMappedEditsRequest_Struct",

		CanonicalName: "Quota_ChatMappedEditsRequest_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Chat.d::Quota_ChatMappedEditsResult_Struct",

		CanonicalName: "Quota_ChatMappedEditsResult_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Comments.d::Thread_CommentMode_Enum",

		CanonicalName: "Thread_CommentMode_Enum",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Comments.d::Thread_CommentThreadState_Enum",

		CanonicalName: "Thread_CommentThreadState_Enum",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Comments.d::Thread_CommentThreadCollapsibleState_Enum",

		CanonicalName: "Thread_CommentThreadCollapsibleState_Enum",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Comments.d::Thread_CommentThreadApplicability_Enum",

		CanonicalName: "Thread_CommentThreadApplicability_Enum",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Comments.d::Thread_CommentThread_Struct",

		CanonicalName: "Thread_CommentThread_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Comments.d::Thread_CommentThreadUpdate_Struct",

		CanonicalName: "Thread_CommentThreadUpdate_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Comments.d::Thread_CommentThreadChangeEvent_Struct",

		CanonicalName: "Thread_CommentThreadChangeEvent_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Comments.d::Content_CommentAuthorInformation_Struct",

		CanonicalName: "Content_CommentAuthorInformation_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Comments.d::Content_Comment_Struct",

		CanonicalName: "Content_Comment_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Configuration.d::Initialization_Struct",

		CanonicalName: "Initialization_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Configuration.d::InspectResult_Struct",

		CanonicalName: "InspectResult_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Configuration.d::Overrides_Struct",

		CanonicalName: "Overrides_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Configuration.d::ProviderScope_Enum",

		CanonicalName: "ProviderScope_Enum",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Configuration.d::Scope_Enum",

		CanonicalName: "Scope_Enum",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Configuration.d::Target_Enum",

		CanonicalName: "Target_Enum",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Configuration.d::Update_Struct",

		CanonicalName: "Update_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Debug.d::Session_DebugConfigurationProviderTriggerKind_Enum",

		CanonicalName: "Session_DebugConfigurationProviderTriggerKind_Enum",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Debug.d::Session_DebugSession_Struct",

		CanonicalName: "Session_DebugSession_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Debug.d::Session_DebugSessionCustomEvent_Struct",

		CanonicalName: "Session_DebugSessionCustomEvent_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Debug.d::Session_DebugSessionOptions_Struct",

		CanonicalName: "Session_DebugSessionOptions_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Debug.d::Session_DebugConsoleMessage_Struct",

		CanonicalName: "Session_DebugConsoleMessage_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Debug.d::Inspect_DebugStackFrame_Struct",

		CanonicalName: "Inspect_DebugStackFrame_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Debug.d::Inspect_DebugThread_Struct",

		CanonicalName: "Inspect_DebugThread_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Debug.d::Inspect_DebugScope_Struct",

		CanonicalName: "Inspect_DebugScope_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Debug.d::Inspect_DebugVariable_Struct",

		CanonicalName: "Inspect_DebugVariable_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Debug.d::Breakpoint_Breakpoint_Struct",

		CanonicalName: "Breakpoint_Breakpoint_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Debug.d::Breakpoint_SourceBreakpoint_Struct",

		CanonicalName: "Breakpoint_SourceBreakpoint_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Debug.d::Breakpoint_FunctionBreakpoint_Struct",

		CanonicalName: "Breakpoint_FunctionBreakpoint_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Debug.d::Breakpoint_BreakpointEntry_Struct",

		CanonicalName: "Breakpoint_BreakpointEntry_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Debug.d::Adapter_DebugAdapterExecutable_Struct",

		CanonicalName: "Adapter_DebugAdapterExecutable_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Debug.d::Adapter_DebugAdapterServer_Struct",

		CanonicalName: "Adapter_DebugAdapterServer_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Debug.d::Adapter_DebugAdapterNamedPipeServer_Struct",

		CanonicalName: "Adapter_DebugAdapterNamedPipeServer_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Debug.d::Adapter_DebugAdapterDescriptor_Enum",

		CanonicalName: "Adapter_DebugAdapterDescriptor_Enum",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Decoration.d::FileDecoration",

		CanonicalName: "FileDecoration",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Diagnostic.d::DiagnosticChangeEvent_Struct",

		CanonicalName: "DiagnosticChangeEvent_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Diagnostic.d::DiagnosticCollection_Struct",

		CanonicalName: "DiagnosticCollection_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Diagnostic.d::MarkerData_Struct",

		CanonicalName: "MarkerData_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Diagnostic.d::MarkerSeverity_Enum",

		CanonicalName: "MarkerSeverity_Enum",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Document.d::ModelContentChange_Struct",

		CanonicalName: "ModelContentChange_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Document.d::TextDocumentInfo_Struct",

		CanonicalName: "TextDocumentInfo_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::DTO.d::Struct",

		CanonicalName: "RuntimeDTO",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::FileSystem.d::Stat_Mapping_Loss",

		CanonicalName: "Stat_Mapping_Loss",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::FileSystem.d::Stat_Mapping_Field",

		CanonicalName: "Stat_Mapping_Field",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Field",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::FileSystem.d::Stat_Struct",

		CanonicalName: "Stat_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::FileSystem.d::Type_Bits_Record_Struct",

		CanonicalName: "Type_Bits_Record_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::FileSystem.d::Type_Enum",

		CanonicalName: "Type_Enum",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::IPC.d::HealthStatus_SeverityLevel_Enum",

		CanonicalName: "HealthStatus_SeverityLevel_Enum",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::IPC.d::MessageType_MessagePriority_Enum",

		CanonicalName: "MessageType_MessagePriority_Enum",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::IPC.d::Target_Enum",

		CanonicalName: "Target_Enum",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::LanguageFeature.d::Completion_CompletionContext_Struct",

		CanonicalName: "Completion_CompletionContext_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::LanguageFeature.d::Completion_CompletionContext_TriggerKind_Enum",

		CanonicalName: "Completion_CompletionContext_TriggerKind_Enum",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::LanguageFeature.d::Completion_CompletionItem_Struct",

		CanonicalName: "Completion_CompletionItem_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::LanguageFeature.d::Completion_CompletionList_Struct",

		CanonicalName: "Completion_CompletionList_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::LanguageFeature.d::Span_HoverResult_Struct",

		CanonicalName: "Span_HoverResult_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::LanguageFeature.d::Span_MarkdownString_Struct",

		CanonicalName: "Span_MarkdownString_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::LanguageFeature.d::Span_Location_Struct",

		CanonicalName: "Span_Location_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::LanguageFeature.d::Span_Position_Struct",

		CanonicalName: "Span_Position_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::LanguageFeature.d::Span_Range_Struct",

		CanonicalName: "Span_Range_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::LanguageFeature.d::Span_TextEdit_Struct",

		CanonicalName: "Span_TextEdit_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::LanguageFeature.d::Language_LanguageStatusItem_LanguageStatusSeverity_Enum",

		CanonicalName: "Language_LanguageStatusItem_LanguageStatusSeverity_Enum",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::LanguageFeature.d::Language_LanguageStatusItem_Struct",

		CanonicalName: "Language_LanguageStatusItem_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::LanguageFeature.d::Language_ProviderType_Enum",

		CanonicalName: "Language_ProviderType_Enum",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::LanguageFeature.d::Language_SyntaxHighlighting_SyntaxHighlightingTokenFontStyle_Enum",

		CanonicalName: "Language_SyntaxHighlighting_SyntaxHighlightingTokenFontStyle_Enum",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::LanguageFeature.d::Language_SyntaxHighlighting_Token_Struct",

		CanonicalName: "Language_SyntaxHighlighting_Token_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::LanguageFeature.d::Language_SyntaxHighlighting_Struct",

		CanonicalName: "Language_SyntaxHighlighting_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::LanguageModel.d::Chat_LanguageModelChatMessageRole_Enum",

		CanonicalName: "Chat_LanguageModelChatMessageRole_Enum",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::LanguageModel.d::Chat_LanguageModelChatMessage_Struct",

		CanonicalName: "Chat_LanguageModelChatMessage_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::LanguageModel.d::Chat_LanguageModelChatTool_Struct",

		CanonicalName: "Chat_LanguageModelChatTool_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::LanguageModel.d::Chat_LanguageModelToolCall_Struct",

		CanonicalName: "Chat_LanguageModelToolCall_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::LanguageModel.d::Chat_LanguageModelToolResult_Struct",

		CanonicalName: "Chat_LanguageModelToolResult_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::LanguageModel.d::Tool_MCPStdioServerDefinition_Struct",

		CanonicalName: "Tool_MCPStdioServerDefinition_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::LanguageModel.d::Tool_MCPHTTPServerDefinition_Struct",

		CanonicalName: "Tool_MCPHTTPServerDefinition_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::LanguageModel.d::Tool_LanguageModelToolInformation_Struct",

		CanonicalName: "Tool_LanguageModelToolInformation_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::LanguageModel.d::Tool_LanguageModelToolDefinition_Struct",

		CanonicalName: "Tool_LanguageModelToolDefinition_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::LanguageModel.d::Tool_LanguageModelProxy_Struct",

		CanonicalName: "Tool_LanguageModelProxy_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Localization.d::Bundle_Struct",

		CanonicalName: "Bundle_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Localization.d::Locale_Struct",

		CanonicalName: "Locale_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Notebook.d::Cell_NotebookCellKind_Enum",

		CanonicalName: "Cell_NotebookCellKind_Enum",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Notebook.d::Cell_NotebookCellExecutionState_Enum",

		CanonicalName: "Cell_NotebookCellExecutionState_Enum",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Notebook.d::Cell_NotebookCellData_Struct",

		CanonicalName: "Cell_NotebookCellData_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Notebook.d::Cell_NotebookCellOutput_Struct",

		CanonicalName: "Cell_NotebookCellOutput_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Notebook.d::Cell_NotebookCellOutputItem_Struct",

		CanonicalName: "Cell_NotebookCellOutputItem_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Notebook.d::Cell_NotebookCell_Struct",

		CanonicalName: "Cell_NotebookCell_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Notebook.d::Document_NotebookControllerAffinity_Enum",

		CanonicalName: "Document_NotebookControllerAffinity_Enum",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Notebook.d::Document_NotebookRange_Struct",

		CanonicalName: "Document_NotebookRange_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Notebook.d::Document_NotebookData_Struct",

		CanonicalName: "Document_NotebookData_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Notebook.d::Document_NotebookDocument_Struct",

		CanonicalName: "Document_NotebookDocument_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Progress.d::ProgressLocation_Enum",

		CanonicalName: "ProgressLocation_Enum",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Progress.d::ProgressOptions_Struct",

		CanonicalName: "ProgressOptions_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::SourceControlManagement.d::Create_Struct",

		CanonicalName: "Create_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::SourceControlManagement.d::Group_Struct",

		CanonicalName: "Group_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::SourceControlManagement.d::GroupUpdate_Struct",

		CanonicalName: "GroupUpdate_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::SourceControlManagement.d::InputBox_Struct",

		CanonicalName: "InputBox_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::SourceControlManagement.d::Provider_Struct",

		CanonicalName: "Provider_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::SourceControlManagement.d::QuickDiff_QuickDiffProvider_Struct",

		CanonicalName: "QuickDiff_QuickDiffProvider_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::SourceControlManagement.d::QuickDiff_QuickDiffState_Struct",

		CanonicalName: "QuickDiff_QuickDiffState_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::SourceControlManagement.d::Resource_Struct",

		CanonicalName: "Resource_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::SourceControlManagement.d::Update_Struct",

		CanonicalName: "Update_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::StatusBar.d::Struct",

		CanonicalName: "StatusBarDTORow",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Storage.d::StorageChangeEvent_Struct",

		CanonicalName: "StorageChangeEvent_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Storage.d::StorageEntry_Struct",

		CanonicalName: "StorageEntry_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Tasks.d::Option_TaskScope_Enum",

		CanonicalName: "Option_TaskScope_Enum",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Tasks.d::Option_TaskRevealKind_Enum",

		CanonicalName: "Option_TaskRevealKind_Enum",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Tasks.d::Option_TaskPanelKind_Enum",

		CanonicalName: "Option_TaskPanelKind_Enum",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Tasks.d::Option_TaskRunOn_Enum",

		CanonicalName: "Option_TaskRunOn_Enum",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Tasks.d::Option_TaskPresentationOptions_Struct",

		CanonicalName: "Option_TaskPresentationOptions_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Tasks.d::Execution_Task_Struct",

		CanonicalName: "Execution_Task_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Tasks.d::Execution_TaskExecution_Struct",

		CanonicalName: "Execution_TaskExecution_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Tasks.d::Execution_TaskProcess_Struct",

		CanonicalName: "Execution_TaskProcess_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Testing.d::Item_TestRunProfileKind_Enum",

		CanonicalName: "Item_TestRunProfileKind_Enum",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Testing.d::Item_TestResultState_Enum",

		CanonicalName: "Item_TestResultState_Enum",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Testing.d::Item_TestItem_Struct",

		CanonicalName: "Item_TestItem_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Testing.d::Item_TestRunRequest_Struct",

		CanonicalName: "Item_TestRunRequest_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Testing.d::Item_TestMessage_Struct",

		CanonicalName: "Item_TestMessage_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Testing.d::Item_TestMessageStackFrame_Struct",

		CanonicalName: "Item_TestMessageStackFrame_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Testing.d::Item_TestCoverageCount_Struct",

		CanonicalName: "Item_TestCoverageCount_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Testing.d::Run_TestRun_Struct",

		CanonicalName: "Run_TestRun_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Testing.d::Run_TestResult_Struct",

		CanonicalName: "Run_TestResult_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::TreeView.d::Item_Struct",

		CanonicalName: "Item_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::TreeView.d::Options_Struct",

		CanonicalName: "Options_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::UserInterface.d::Dialogs_Dialog_Struct",

		CanonicalName: "Dialogs_Dialog_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::UserInterface.d::Dialogs_FileFilter_Struct",

		CanonicalName: "Dialogs_FileFilter_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::UserInterface.d::Dialogs_Message_Struct",

		CanonicalName: "Dialogs_Message_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::UserInterface.d::Dialogs_Severity_Enum",

		CanonicalName: "Dialogs_Severity_Enum",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::UserInterface.d::Dialogs_OpenDialog_Struct",

		CanonicalName: "Dialogs_OpenDialog_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::UserInterface.d::Dialogs_SaveDialog_Struct",

		CanonicalName: "Dialogs_SaveDialog_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::UserInterface.d::Prompts_InputBox_Struct",

		CanonicalName: "Prompts_InputBox_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::UserInterface.d::Prompts_QuickPickItem_Struct",

		CanonicalName: "Prompts_QuickPickItem_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::UserInterface.d::Prompts_QuickPick_Struct",

		CanonicalName: "Prompts_QuickPick_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Webview.d::Struct",

		CanonicalName: "WebviewDTORow",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Window.d::Link_LinkPresentationStatus_Struct",

		CanonicalName: "Link_LinkPresentationStatus_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Window.d::Link_LinkPresentationChanges_Struct",

		CanonicalName: "Link_LinkPresentationChanges_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Window.d::Link_LinkPresentationData_Struct",

		CanonicalName: "Link_LinkPresentationData_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Window.d::Link_LinkPresentationRule_Struct",

		CanonicalName: "Link_LinkPresentationRule_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Window.d::Share_ShareProvider_Struct",

		CanonicalName: "Share_ShareProvider_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Window.d::Share_ShareableItem_Struct",

		CanonicalName: "Share_ShareableItem_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Window.d::Share_ProfileContentHandler_Struct",

		CanonicalName: "Share_ProfileContentHandler_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Window.d::Editor_TextEditorSelectionChangeKind_Enum",

		CanonicalName: "Editor_TextEditorSelectionChangeKind_Enum",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Window.d::Editor_TextEditorRevealType_Enum",

		CanonicalName: "Editor_TextEditorRevealType_Enum",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Window.d::Editor_TextEditor_Struct",

		CanonicalName: "Editor_TextEditor_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Window.d::Session_BrowserTab_Struct",

		CanonicalName: "Session_BrowserTab_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Window.d::Session_QuickPickSession_Struct",

		CanonicalName: "Session_QuickPickSession_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Window.d::Session_InputBoxSession_Struct",

		CanonicalName: "Session_InputBoxSession_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Window.d::State_ColorThemeKind_Enum",

		CanonicalName: "State_ColorThemeKind_Enum",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Window.d::State_WindowState_Struct",

		CanonicalName: "State_WindowState_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Window.d::State_ColorTheme_Struct",

		CanonicalName: "State_ColorTheme_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Window.d::State_WindowStateSnapshot_Struct",

		CanonicalName: "State_WindowStateSnapshot_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Window.d::Tab_TabInputKind_Enum",

		CanonicalName: "Tab_TabInputKind_Enum",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Window.d::Tab_Tab_Struct",

		CanonicalName: "Tab_Tab_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Window.d::Tab_TabGroup_Struct",

		CanonicalName: "Tab_TabGroup_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Window.d::Tab_TabGroups_Struct",

		CanonicalName: "Tab_TabGroups_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Workspace.d::FileEvent_FileCreateEvent_Struct",

		CanonicalName: "FileEvent_FileCreateEvent_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Workspace.d::FileEvent_FileDeleteEvent_Struct",

		CanonicalName: "FileEvent_FileDeleteEvent_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Workspace.d::FileEvent_FileRenamePair_Struct",

		CanonicalName: "FileEvent_FileRenamePair_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Workspace.d::FileEvent_FileRenameEvent_Struct",

		CanonicalName: "FileEvent_FileRenameEvent_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Workspace.d::Match_TextSearchRequestOptions_Struct",

		CanonicalName: "Match_TextSearchRequestOptions_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Workspace.d::Match_ColumnRange_Struct",

		CanonicalName: "Match_ColumnRange_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Workspace.d::Match_CaptureGroup_Struct",

		CanonicalName: "Match_CaptureGroup_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Workspace.d::Match_TextMatch_Struct",

		CanonicalName: "Match_TextMatch_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Workspace.d::Match_FileMatch_Struct",

		CanonicalName: "Match_FileMatch_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Workspace.d::TextDiff_TextDiffOptions_Struct",

		CanonicalName: "TextDiff_TextDiffOptions_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Workspace.d::TextDiff_TextDiffInnerChange_Struct",

		CanonicalName: "TextDiff_TextDiffInnerChange_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Workspace.d::TextDiff_TextDiffChange_Struct",

		CanonicalName: "TextDiff_TextDiffChange_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Workspace.d::TextDiff_TextDiffMove_Struct",

		CanonicalName: "TextDiff_TextDiffMove_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Workspace.d::TextDiff_TextDiffComplete_Struct",

		CanonicalName: "TextDiff_TextDiffComplete_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Workspace.d::TextDiff_TextDiffResponse_Struct",

		CanonicalName: "TextDiff_TextDiffResponse_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Workspace.d::Folder_WorkspaceFolder_Struct",

		CanonicalName: "Folder_WorkspaceFolder_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Workspace.d::Folder_WorkspaceFoldersChangeEvent_Struct",

		CanonicalName: "Folder_WorkspaceFoldersChangeEvent_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Workspace.d::Folder_WorkspaceEditUndoStep_Struct",

		CanonicalName: "Folder_WorkspaceEditUndoStep_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Workspace.d::Folder_RemoteExecServer_Struct",

		CanonicalName: "Folder_RemoteExecServer_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Workspace.d::Folder_WorkspaceFolderRef_Struct",

		CanonicalName: "Folder_WorkspaceFolderRef_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Workspace.d::Search_Shared_SearchOptions_Struct",

		CanonicalName: "Search_Shared_SearchOptions_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Workspace.d::Search_FileSearch_FindFiles2Options_Struct",

		CanonicalName: "Search_FileSearch_FindFiles2Options_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Workspace.d::Search_FileSearch_ExcludeSettingOptions_Enum",

		CanonicalName: "Search_FileSearch_ExcludeSettingOptions_Enum",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Workspace.d::Search_FileSearch_FileSearchQuery_Struct",

		CanonicalName: "Search_FileSearch_FileSearchQuery_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Workspace.d::Search_FileSearch_FileSearchOptions_Struct",

		CanonicalName: "Search_FileSearch_FileSearchOptions_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Workspace.d::Search_TextSearch_TextSearchQuery_Struct",

		CanonicalName: "Search_TextSearch_TextSearchQuery_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Workspace.d::Search_TextSearch_TextSearchPreviewOptions_Struct",

		CanonicalName: "Search_TextSearch_TextSearchPreviewOptions_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Workspace.d::Search_TextSearch_TextSearchOptions_Struct",

		CanonicalName: "Search_TextSearch_TextSearchOptions_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Workspace.d::Search_TextSearch_TextSearchResult_Struct",

		CanonicalName: "Search_TextSearch_TextSearchResult_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Workspace.d::Search_TextSearch_TextSearchComplete_Struct",

		CanonicalName: "Search_TextSearch_TextSearchComplete_Struct",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::NLS::Locales::UpstreamLocale",

		CanonicalName: "UpstreamLocale",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::NLS::Locales::UpstreamLocaleRowValues",

		CanonicalName: "UpstreamLocaleRowValues",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::NLS::Locales::LocaleLabel",

		CanonicalName: "LocaleLabel",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::NLS::Locales::LocaleLabelRowValues",

		CanonicalName: "LocaleLabelRowValues",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::NLS::PackageBundles::PackageNLSRow",

		CanonicalName: "PackageNLSRow",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::NLS::PackageBundles::PackageNLSKey",

		CanonicalName: "PackageNLSKey",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Generated::NLS::PackageBundles::PackageNLSRowValues",

		CanonicalName: "PackageNLSRowValues",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Shell::Node::Type::NodeShell::NodeShell",

		CanonicalName: "NodeShell",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Shell::Node::NodeShell",

		CanonicalName: "NodeShell",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Shell::RouteShell::Derive::PackForRoute::Route",

		CanonicalName: "Route",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Shell::RouteShell::Derive::ShellForRoute::Route",

		CanonicalName: "Route",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Shell::RouteShell::Type::Embedder::Embedder",

		CanonicalName: "Embedder",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Shell::RouteShell::Type::PackName::PackName",

		CanonicalName: "PackName",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Shell::RouteShell::Type::ShellRow::ShellRow",

		CanonicalName: "ShellRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Shell::RouteShell::Type::Variant::Variant",

		CanonicalName: "Variant",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Shell::RouteShell::Type::WorkbenchType::WorkbenchType",

		CanonicalName: "WorkbenchType",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Types::Upstream::Platform.d::Platform",

		CanonicalName: "Platform",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Types::Upstream::URI.d::URIComponents",

		CanonicalName: "URIComponents",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Upstream_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Types::Upstream::URI.d::URI",

		CanonicalName: "URI",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Workbench::Boot::Function::AdvanceWorkbenchLifecycle::Clock",

		CanonicalName: "Clock",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Workbench::Boot::Function::WaitForHostInvoke::Clock",

		CanonicalName: "Clock",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Workbench::Boot::Function::WaitForServices::Clock",

		CanonicalName: "Clock",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Workbench::Boot::Function::WaitForServices::Timer",

		CanonicalName: "Timer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Workbench::Boot::Function::WaitForTauriInvoke::Clock",

		CanonicalName: "Clock",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Workbench::Boot::Type::InstalledHost::InstalledHost",

		CanonicalName: "InstalledHost",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Workbench::Boot::Type::InvokeFn::InvokeFn",

		CanonicalName: "InvokeFunction",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_FullWord",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Workbench::BrowserProxy::Services::Proxy::MountainProxy",

		CanonicalName: "MountainProxy",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Workbench::BrowserProxy::Workbench::MountainProxyWindow",

		CanonicalName: "MountainProxyWindow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Workbench::Electron::OTelBridge::Timer",

		CanonicalName: "Timer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Workbench::Electron::OTelBridge::PendingSpan",

		CanonicalName: "PendingSpan",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Workbench::Electron::Traceparent::Bridge::Type::TraceContext::TraceContext",

		CanonicalName: "TraceContext",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Context",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Source::Workbench::TestHarness::vendor::mocha::Runner",

		CanonicalName: "Runner",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Test::AccessibilityParity.test::FakeElement",

		CanonicalName: "FakeElement",

		NewPath: None,

		Classification: "Test_Reviewed_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Test::AlertFallback.test::FakeElement",

		CanonicalName: "FakeElement",

		NewPath: None,

		Classification: "Test_Reviewed_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Test::FakeBridge::Class::FakeEmitter::FakeEmitter",

		CanonicalName: "FakeEmitter",

		NewPath: None,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Test::FakeBridge::Interface::FakeBridge::FakeBridge",

		CanonicalName: "FakeBridge",

		NewPath: None,

		Classification: "Test_Reviewed_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Test::FakeBridge::Type::FakeDispatchedEvent::FakeDispatchedEvent",

		CanonicalName: "FakeDispatchedEvent",

		NewPath: None,

		Classification: "Test_Reviewed_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Test::FakeBridge::Type::FakeEventTarget::FakeEventTarget",

		CanonicalName: "FakeEventTarget",

		NewPath: None,

		Classification: "Test_Reviewed_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Test::FakeBridge::Type::FakeTauriCall::FakeTauriCall",

		CanonicalName: "FakeTauriCall",

		NewPath: None,

		Classification: "Test_Reviewed_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Test::Progress.test::ReportLike",

		CanonicalName: "ReportLike",

		NewPath: None,

		Classification: "Test_Reviewed_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Test::Progress.test::TaskFn",

		CanonicalName: "TaskFunction",

		NewPath: None,

		Classification: "Test_RenamePropagate_Function_FullWord",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Sky::Test::RendererBridge.test::gRPCRendererClient",

		CanonicalName: "gRPCRendererClient",

		NewPath: None,

		Classification: "Test_Reviewed_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Configuration::Defines::DefineKind",

		CanonicalName: "DefineKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Configuration::Route::Contract::MappingRow::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Configuration::Route::Contract::Route::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Configuration::Route::Contract::RouteAxes::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Configuration::Route::Contract::RouteShape::Type",

		CanonicalName: "ContractRouteShape",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Configuration::Route::Dimension::CompileValue::Type",

		CanonicalName: "DimensionCompileValue",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Configuration::Route::Dimension::ExtensionHostValue::Type",

		CanonicalName: "DimensionExtensionHostValue",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Configuration::Route::Dimension::HostMode::Type",

		CanonicalName: "DimensionHostMode",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Configuration::Route::Dimension::ShellValue::Type",

		CanonicalName: "DimensionShellValue",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Configuration::Route::Dimension::TransportValue::Type",

		CanonicalName: "DimensionTransportValue",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Configuration::Route::Dimension::WindowMode::Type",

		CanonicalName: "DimensionWindowMode",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Configuration::Route::Dimension::WorkbenchValue::Type",

		CanonicalName: "DimensionWorkbenchValue",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Configuration::Route::Dimension::WorkspaceMode::Type",

		CanonicalName: "DimensionWorkspaceMode",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Configuration::Route::Plan::RendererPlanType::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Configuration::Route::Plan::TransportSelection::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Configuration::RouteCatalog::Type::CatalogEntry::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Configuration::RouteCatalog::Type::CatalogShape::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Configuration::RouteCatalog::Type::CatalogStatus::Type",

		CanonicalName: "TypeCatalogStatus",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::FileSystem::Error::FileSystemProviderError::Class::FileExistsError::Class",

		CanonicalName: "Class",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::FileSystem::Error::FileSystemProviderError::Class::FileNotFoundError::Class",

		CanonicalName: "Class",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::FileSystem::Error::FileSystemProviderError::Class::FileSystemProviderError::Class",

		CanonicalName: "Class",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::FileSystem::Error::FileSystemProviderError::Class::InvalidPathError::Class",

		CanonicalName: "Class",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::FileSystem::Error::FileSystemProviderError::Class::NotSupportedError::Class",

		CanonicalName: "Class",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::FileSystem::Error::FileSystemProviderError::Class::PermissionError::Class",

		CanonicalName: "Class",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::FileSystem::Error::FileSystemProviderError::Class::UnknownFileSystemError::Class",

		CanonicalName: "Class",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::FileSystem::Implementation::FileSystemProviderImplementation::WatchRegistration",

		CanonicalName: "WatchRegistration",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::FileSystem::Implementation::FileSystemProviderImplementation::MountainFileSystemProvider",

		CanonicalName: "MountainFileSystemProvider",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::FileSystem::Implementation::WatchRegistry::ParsedPattern",

		CanonicalName: "ParsedPattern",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::FileSystem::Implementation::WatchRegistry::WatchRegistrationOptions",

		CanonicalName: "WatchRegistrationOptions",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::FileSystem::Implementation::WatchRegistry::WatchRegistration",

		CanonicalName: "WatchRegistration",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::FileSystem::Implementation::WatchRegistry::WatchFileChange",

		CanonicalName: "WatchFileChange",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::FileSystem::Interface::FileSystemProvider::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::FileSystem::Type::FileSystemType::Error::FileSystemError::Class",

		CanonicalName: "Class",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::FileSystem::Type::FileSystemType::Error::FileSystemErrorCode::Enum",

		CanonicalName: "ErrorFileSystemErrorCode",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::FileSystem::Type::FileSystemType::Interface::IDisposable::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::FileSystem::Type::FileSystemType::Interface::IFileSystemProvider::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::FileSystem::Type::FileSystemType::Interface::IFileWriteOptions::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::FileSystem::Type::FileSystemType::Interface::IStat::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::FileSystem::Type::FileSystemType::Interface::IWatchOptions::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Function::Install::Function::CreateProcess::ISandboxConfiguration::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Function::Install::Function::CreateProcess::ISandboxNodeProcess::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Function::Install::Function::Platform::NavigatorLike",

		CanonicalName: "NavigatorLike",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Function::Install::Function::ResolveConfiguration::LandEnvironmentDescriptor",

		CanonicalName: "LandEnvironmentDescriptor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Function::Install::Function::ResolveConfiguration::ProjectedEnvironmentDescriptor",

		CanonicalName: "ProjectedEnvironmentDescriptor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Function::Install::Function::ResolveConfiguration::Clock",

		CanonicalName: "Clock",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Function::Install::Function::ResolveConfiguration::LandProduct",

		CanonicalName: "LandProduct",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Function::MessagePort::AcquireExtensionHostPort::Clock",

		CanonicalName: "Clock",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Function::MessagePort::AcquireExtensionHostPort::ForwardFrame",

		CanonicalName: "ForwardFrame",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Function::MessagePort::AcquireExtensionHostPort::PortSession",

		CanonicalName: "PortSession",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Function::MessagePort::ExtensionHostSession::ForwardFrame",

		CanonicalName: "ForwardFrame",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Function::MessagePort::ExtensionHostSession::PortSession",

		CanonicalName: "PortSession",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Function::MessagePort::ExtensionHostSession::ExtensionHostSession",

		CanonicalName: "ExtensionHostSession",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::IPC::ChannelEvent::LandEnvironmentDescriptor",

		CanonicalName: "LandEnvironmentDescriptor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::IPC::ChannelEvent::ChannelEventBridgeEntry",

		CanonicalName: "ChannelEventBridgeEntry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::IPC::CoverageUnavailable::CoverageUnavailableError::Class",

		CanonicalName: "Class",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::IPC::CoverageUnavailable::CoverageUnavailableReport::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::IPC::FileSystemError::FileSystemErrorMark::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::IPC::Generated::ChannelEvent::ChannelEventBridgeRow",

		CanonicalName: "ChannelEventBridgeRow",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Preload::Subscription",

		CanonicalName: "Subscription",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Registry::Tiles::Type::Kind::Type",

		CanonicalName: "TypeKindType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Registry::Tiles::Type::Tile::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Service::Correlation::Class::CancelledError::Class",

		CanonicalName: "Class",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Service::Correlation::Function::RequestWithCancellation::Timer",

		CanonicalName: "Timer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Service::Correlation::Type::Cancellation::Type",

		CanonicalName: "TypeCancellationType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Service::Correlation::Type::CancellationTokenLike::Type",

		CanonicalName: "TypeCancellationTokenLike",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Service::Correlation::Type::InvokeFn::Type",

		CanonicalName: "TypeInvokeFunction",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Service::Correlation::Type::Outcome::Type",

		CanonicalName: "TypeOutcomeType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Service::DisposableLeakTracker::Type::WarnLogger::Type",

		CanonicalName: "TypeWarnLogger",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Service::gRPCChannelClient::Client::CreategRPCChannelClient::GenericResponse",

		CanonicalName: "GenericResponse",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Service::gRPCChannelClient::Contract::Channel::gRPCCallOptions::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Service::gRPCChannelClient::Contract::Channel::gRPCChannel::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Service::gRPCChannelClient::Contract::Channel::gRPCChannelClient::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Service::gRPCChannelClient::Contract::Channel::gRPCChannelClientOptions::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Service::gRPCChannelClient::Contract::Channel::gRPCChannelEvent::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Service::gRPCChannelClient::Contract::Channel::gRPCStreamHandlers::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Service::gRPCChannelClient::Contract::Channel::gRPCStreamSession::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Service::gRPCChannelClient::Contract::Channel::gRPCSubscription::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Service::gRPCChannelClient::Contract::Channel::gRPCWatchEvent::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Service::gRPCChannelClient::Contract::Transport::gRPCBidiStream::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Service::gRPCChannelClient::Contract::Transport::gRPCRequestOptions::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Service::gRPCChannelClient::Contract::Transport::gRPCServerStream::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Service::gRPCChannelClient::Contract::Transport::gRPCTransport::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Service::gRPCChannelClient::Contract::Transport::gRPCTransportStrategy::Type",

		CanonicalName: "TransportgRPCTransportStrategy",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Service::gRPCChannelClient::Contract::Transport::gRPCUnaryResult::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Service::gRPCChannelClient::Error::RendererRPCError::Class",

		CanonicalName: "Class",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Service::gRPCChannelClient::Support::RequestSignal::Clock",

		CanonicalName: "Clock",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Service::gRPCChannelClient::Support::RequestSignal::Timer",

		CanonicalName: "Timer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Service::MistWebSocketTransport::Error::MistTimeoutError::Class",

		CanonicalName: "Class",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Service::MistWebSocketTransport::State::Clock",

		CanonicalName: "Clock",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Service::MistWebSocketTransport::State::Timer",

		CanonicalName: "Timer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Service::OfflineCache::Function::IsOffline::Route",

		CanonicalName: "Route",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Service::OfflineCache::Type::ServiceWorkerContainerLike::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Service::RendererRegistry::Function::CreateRendererRegistry::Route",

		CanonicalName: "Route",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Service::RendererRegistry::Function::DefaultRendererFactory::Route",

		CanonicalName: "Route",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Service::RendererRegistry::Type::RendererFactory::Type",

		CanonicalName: "TypeRendererFactory",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Service::RendererRegistry::Type::RendererRegistry::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Service::RendererRegistry::Type::RendererScope::Type",

		CanonicalName: "TypeRendererScope",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Scope_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Service::RendererRegistry::Type::RendererService::Type",

		CanonicalName: "TypeRendererService",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Service::ServerWebSocketClient::Function::ServerWebSocketFactory::Route",

		CanonicalName: "Route",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Service::ServerWebSocketClient::Type::ServerWebSocketClient::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Service::ServerWebSocketClient::Type::ServerWebSocketOptions::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Service::ServerWebSocketClient::Type::WebSocketConstructor::Type",

		CanonicalName: "TypeWebSocketConstructor",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Service::ServerWebSocketClient::Type::WebSocketLike::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Service::ServerWebSocketClient::Type::WebSocketSocketAdapter::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Service::TauriChannelClient::Function::CreateTauriChannelProtocol::SealedBatch",

		CanonicalName: "SealedBatch",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Service::TauriChannelClient::Type::ChannelInvoke::Type",

		CanonicalName: "TypeChannelInvoke",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Service::TauriChannelClient::Type::ChannelListen::Type",

		CanonicalName: "TypeChannelListen",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Service::TauriChannelClient::Type::TauriChannelClient::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Service::TauriChannelClient::Type::TauriChannelHandle::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Service::TauriChannelClient::Type::TauriChannelOptions::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Service::TauriChannelClient::Type::TauriChannelProtocol::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Service::TauriMainProcessService::Dispatch::TauriMountainDispatch::Cancellation",

		CanonicalName: "Cancellation",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Service::TauriMainProcessService::Dispatch::TauriMountainDispatch::InvokeFn",

		CanonicalName: "InvokeFunction",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_FullWord",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Service::TauriMainProcessService::Dispatch::TauriMountainDispatch::Class",

		CanonicalName: "Class",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Service::TauriMainProcessService::Service::TauriChannel::Class",

		CanonicalName: "Class",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Service::TauriMainProcessService::Service::TauriMainProcessService::Class",

		CanonicalName: "Class",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Service::TauriMainProcessService::State::Clock",

		CanonicalName: "Clock",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Service::TauriMainProcessService::State::Timer",

		CanonicalName: "Timer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Service::TauriMainProcessService::Type::IChannel::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Service::TauriMainProcessService::Type::VSCodeEvent::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Shim::AsyncProxy::AnyCallback",

		CanonicalName: "AnyCallback",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Shim::QuickInputRedirect::Interface::InputBoxLike::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Shim::QuickInputRedirect::Interface::InputBoxOptionsLike::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Shim::QuickInputRedirect::Interface::QuickInputServiceLike::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Shim::QuickInputRedirect::Interface::QuickPickItemLike::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Shim::QuickInputRedirect::Interface::QuickPickLike::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Shim::QuickInputRedirect::Interface::QuickPickOptionsLike::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Shim::RedirectBus::Class",

		CanonicalName: "Class",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Shim::SwallowMap::Class",

		CanonicalName: "Class",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Shim::Type::FlowDirection::Type",

		CanonicalName: "TypeFlowDirection",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Shim::Type::RedirectHandler::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Shim::Type::RedirectTarget::Type",

		CanonicalName: "TypeRedirectTarget",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Shim::Type::ShimEvent::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Shim::Type::ShimLevel::Type",

		CanonicalName: "TypeShimLevel",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Shim::Type::SwallowAction::Type",

		CanonicalName: "TypeSwallowAction",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Shim::Type::SwallowDecision::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Shim::Type::SwallowRule::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Transport::Codec::Connect::ConnectEndStream::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Transport::Codec::Connect::ConnectStreamError::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Transport::Codec::Frame::DrainedFrames::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Transport::Codec::Frame::FramedMessage::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Transport::Codec::gRPCWeb::gRPCWebTrailers::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Transport::Codec::Message::Type::CancelOperationRequest::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Transport::Codec::Message::Type::Envelope::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Transport::Codec::Message::Type::GenericNotification::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Notification",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Transport::Codec::Message::Type::GenericRequest::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Transport::Codec::Message::Type::GenericResponse::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Transport::Codec::Message::Type::RPCError::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Transport::Codec::Status::gRPCError::Class",

		CanonicalName: "Class",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Transport::Codec::Support::FieldVisitor::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Transport::Codec::Support::Writer::Writer",

		CanonicalName: "Writer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Transport::MountainDispatch::MountainDispatch::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Transport::MountainDispatch::MountainDispatchOptions::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Transport::MountainDispatch::MountainDispatchSubscription::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Types::Error::ConfigurationNotReadyError::Class",

		CanonicalName: "Class",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Types::Error::IPCChannelError::Class",

		CanonicalName: "Class",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Types::Error::SandboxNotReadyError::Class",

		CanonicalName: "Class",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Types::Interface::IPCMessagePort::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Types::Interface::IPCRenderer::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Types::Interface::ISandboxConfiguration::ISandboxConfiguration::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Types::Interface::ISandboxConfiguration::Workspace::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Types::Interface::ProcessEnvironment::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Environment",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Types::Interface::SandboxContext::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Context",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Types::Interface::SandboxGlobals::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Types::Interface::SandboxNodeProcess::ProcessMemoryInfo::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Types::Interface::SandboxNodeProcess::SandboxNodeProcess::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Types::Interface::WebFrame::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Types::Interface::WebUtils::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Types::Rest::Generated::base::common::path.d::ParsedPath",

		CanonicalName: "ParsedPath",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Types::Rest::Generated::base::common::path.d::IPath",

		CanonicalName: "IPath",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Types::Rest::Generated::base::common::platform.d::IProcessEnvironment",

		CanonicalName: "IProcessEnvironment",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Types::Rest::Generated::base::common::platform.d::INodeProcess",

		CanonicalName: "INodeProcess",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Types::Rest::Generated::base::common::platform.d::PlatformName",

		CanonicalName: "PlatformName",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Types::Rest::Generated::base::common::uri.d::URI",

		CanonicalName: "URI",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Types::Rest::Generated::base::common::uri.d::UriComponents",

		CanonicalName: "UriComponents",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Upstream_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Types::Rest::Generated::base::common::uri.d::UriDto",

		CanonicalName: "UriDto",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Upstream_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Types::Rest::Generated::nls.d::ILocalizeInfo",

		CanonicalName: "ILocalizeInfo",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Types::Rest::Generated::nls.d::ILocalizedString",

		CanonicalName: "ILocalizedString",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Types::Rest::Generated::nls.d::INLSLanguagePackConfiguration",

		CanonicalName: "INLSLanguagePackConfiguration",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Types::Rest::Generated::nls.d::INLSConfiguration",

		CanonicalName: "INLSConfiguration",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Types::Rest::Generated::nls.d::ILanguagePack",

		CanonicalName: "ILanguagePack",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Types::Rest::Generated::nls.d::ILanguagePacks",

		CanonicalName: "ILanguagePacks",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Types::Type::IPCMessage::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Types::Type::IPCRendererEvent::Type",

		CanonicalName: "TypeIPCRendererEvent",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Types::Upstream::FileSystemProviderErrorCode.d::FileSystemProviderErrorCode",

		CanonicalName: "FileSystemProviderErrorCode",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Types::Upstream::FileSystemProviderErrorCode.d::FileType",

		CanonicalName: "FileType",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Types::Upstream::Glob.d::IGlobOptions",

		CanonicalName: "IGlobOptions",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Types::Upstream::Glob.d::ParsedPattern",

		CanonicalName: "ParsedPattern",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Utility::Tier::TierRemoteProcedureCallValue",

		CanonicalName: "TierRemoteProcedureCallValue",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Utility::Tier::TierHTTPProxyValue",

		CanonicalName: "TierHTTPProxyValue",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Utility::Tier::TierLoggerValue",

		CanonicalName: "TierLoggerValue",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Utility::Tier::TierFileSystemValue",

		CanonicalName: "TierFileSystemValue",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Utility::Tier::TierFindFilesValue",

		CanonicalName: "TierFindFilesValue",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Utility::Tier::TierGlobValue",

		CanonicalName: "TierGlobValue",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Utility::Tier::TierFileWatcherValue",

		CanonicalName: "TierFileWatcherValue",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Utility::Tier::TierSchemeAssetsValue",

		CanonicalName: "TierSchemeAssetsValue",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Utility::Tier::TierConfigurationValue",

		CanonicalName: "TierConfigurationValue",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Utility::Tier::TierDiagnosticsValue",

		CanonicalName: "TierDiagnosticsValue",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Utility::Tier::TierClipboardValue",

		CanonicalName: "TierClipboardValue",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Utility::Tier::TierOpenExternalValue",

		CanonicalName: "TierOpenExternalValue",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Utility::Tier::TierDocumentMirrorValue",

		CanonicalName: "TierDocumentMirrorValue",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Utility::Tier::TierExtensionActivationValue",

		CanonicalName: "TierExtensionActivationValue",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Utility::Tier::TierExtensionScanValue",

		CanonicalName: "TierExtensionScanValue",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Utility::Tier::TierModuleCacheValue",

		CanonicalName: "TierModuleCacheValue",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Utility::Tier::TierTelemetryValue",

		CanonicalName: "TierTelemetryValue",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Utility::Tier::TierIPCValue",

		CanonicalName: "TierIPCValue",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Utility::Tier::TierTerminalValue",

		CanonicalName: "TierTerminalValue",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Utility::Tier::TierSCMValue",

		CanonicalName: "TierSCMValue",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Utility::Tier::TierDebugValue",

		CanonicalName: "TierDebugValue",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Utility::Tier::TierLanguageFeaturesValue",

		CanonicalName: "TierLanguageFeaturesValue",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Utility::Tier::TierSearchValue",

		CanonicalName: "TierSearchValue",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Utility::Tier::TierOutputChannelValue",

		CanonicalName: "TierOutputChannelValue",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Utility::Tier::TierNativeHostValue",

		CanonicalName: "TierNativeHostValue",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Utility::Tier::TierTreeViewValue",

		CanonicalName: "TierTreeViewValue",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Utility::Tier::TierStorageValue",

		CanonicalName: "TierStorageValue",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Utility::Tier::TierModelValue",

		CanonicalName: "TierModelValue",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Utility::Tier::TierTasksValue",

		CanonicalName: "TierTasksValue",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Utility::Tier::TierAuthValue",

		CanonicalName: "TierAuthValue",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Utility::Tier::TierEncryptionValue",

		CanonicalName: "TierEncryptionValue",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Utility::Tier::TierExtensionHostValue",

		CanonicalName: "TierExtensionHostValue",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Utility::Tier::TierWebSocketValue",

		CanonicalName: "TierWebSocketValue",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Utility::Tier::LandTierGlobals",

		CanonicalName: "LandTierGlobals",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Utility::Tier::ImportMeta",

		CanonicalName: "ImportMeta",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Utility::Tier::LandTierEnvironment",

		CanonicalName: "LandTierEnvironment",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Environment",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Workbench::Implementation::WorkbenchIntegrationImplementation::Clock",

		CanonicalName: "Clock",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Workbench::Implementation::WorkbenchIntegrationImplementation::Timer",

		CanonicalName: "Timer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Workbench::Implementation::WorkbenchIntegrationImplementation::WatchFileChange",

		CanonicalName: "WatchFileChange",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Workbench::Implementation::WorkbenchIntegrationImplementation::ProviderRegistrationResult",

		CanonicalName: "ProviderRegistrationResult",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Workbench::Implementation::WorkbenchIntegrationImplementation::WorkbenchDiagnostics",

		CanonicalName: "WorkbenchDiagnostics",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Workbench::Implementation::WorkbenchIntegrationImplementation::WorkbenchInitState",

		CanonicalName: "WorkbenchInitState",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Workbench::Implementation::WorkbenchIntegrationImplementation::WorkbenchIntegrationConfig",

		CanonicalName: "WorkbenchIntegrationConfiguration",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_FullWord",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Workbench::Implementation::WorkbenchIntegrationImplementation::WorkspaceContext",

		CanonicalName: "WorkspaceContext",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Context",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Workbench::Implementation::WorkbenchIntegrationImplementation::VSCodeWorkspace",

		CanonicalName: "VSCodeWorkspace",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Workbench::Implementation::WorkbenchIntegrationImplementation::VSCodeWorkSpaceFolder",

		CanonicalName: "VSCodeWorkSpaceFolder",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Workbench::Implementation::WorkbenchIntegrationImplementation::VSCodeFileSystemProvider",

		CanonicalName: "VSCodeFileSystemProvider",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Workbench::Implementation::WorkbenchIntegrationImplementation::VSCodeAPI",

		CanonicalName: "VSCodeAPI",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Workbench::Implementation::WorkbenchIntegrationImplementation::WorkbenchFileServiceLike",

		CanonicalName: "WorkbenchFileServiceLike",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Workbench::Implementation::WorkbenchIntegrationImplementation::WorkbenchFileChange",

		CanonicalName: "WorkbenchFileChange",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Workbench::Interface::WorkbenchIntegrationService::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Workbench::Type::WorkbenchIntegrationType::Configuration::ProviderRegistrationResult::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Workbench::Type::WorkbenchIntegrationType::Configuration::WorkbenchDiagnostics::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Workbench::Type::WorkbenchIntegrationType::Configuration::WorkbenchIntegrationConfig::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Workbench::Type::WorkbenchIntegrationType::Configuration::WorkspaceContext::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Context",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Workbench::Type::WorkbenchIntegrationType::Error::WorkbenchIntegrationError::Class",

		CanonicalName: "Class",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Workbench::Type::WorkbenchIntegrationType::Error::WorkbenchIntegrationErrorCode::Enum",

		CanonicalName: "ErrorWorkbenchIntegrationErrorCode",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Workbench::Type::WorkbenchIntegrationType::State::WorkbenchInitState::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Source::Workbench::Type::WorkbenchIntegrationType::State::WorkbenchState::Enum",

		CanonicalName: "StateWorkbenchState",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Test::DisposableLeakTracker.test::Leaky",

		CanonicalName: "Leaky",

		NewPath: None,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Test::ExtensionHostPort.test::FakePort",

		CanonicalName: "FakePort",

		NewPath: None,

		Classification: "Test_Reviewed_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Test::ExtensionHostPort.test::FakeMessageChannel",

		CanonicalName: "FakeMessageChannel",

		NewPath: None,

		Classification: "Test_Reviewed_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Test::gRPCChannelClient.test::gRPCTransport",

		CanonicalName: "gRPCTransport",

		NewPath: None,

		Classification: "Test_Reviewed_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Test::gRPCChannelClient.test::FakeTransportState",

		CanonicalName: "FakeTransportState",

		NewPath: None,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Test::MistTransport.test::FakeSocket",

		CanonicalName: "FakeSocket",

		NewPath: None,

		Classification: "Test_Reviewed_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Test::NativeH2Transport.test::gRPCChannelClient",

		CanonicalName: "gRPCChannelClient",

		NewPath: None,

		Classification: "Test_Reviewed_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Test::NativeH2Transport.test::gRPCStreamSession",

		CanonicalName: "gRPCStreamSession",

		NewPath: None,

		Classification: "Test_Reviewed_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Test::NativeH2Transport.test::FakeStream",

		CanonicalName: "FakeStream",

		NewPath: None,

		Classification: "Test_Reviewed_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Test::NativeH2Transport.test::FakeSession",

		CanonicalName: "FakeSession",

		NewPath: None,

		Classification: "Test_Reviewed_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Test::ServerWebSocketClient.test::FakeWebSocket",

		CanonicalName: "FakeWebSocket",

		NewPath: None,

		Classification: "Test_Reviewed_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Test::ServerWebSocketClient.test::TestWebSocket",

		CanonicalName: "TestWebSocket",

		NewPath: None,

		Classification: "Test_Reviewed_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Test::ShimInterceptors.test::FakeXHR",

		CanonicalName: "FakeXHR",

		NewPath: None,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Test::VinegRPCRoute.test::Route",

		CanonicalName: "Route",

		NewPath: None,

		Classification: "Test_Reviewed_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Wind::Test::WebSocketTier.test::FakeSocket",

		CanonicalName: "FakeSocket",

		NewPath: None,

		Classification: "Test_Reviewed_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Worker::Source::Telemetry::Bridge::CaptureEvent::Properties",

		CanonicalName: "Properties",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Worker::Source::Worker::CSS::Load::Window",

		CanonicalName: "Window",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Worker::Source::Worker::Policy::WorkerApplication::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Worker::Source::Worker::Policy::Window",

		CanonicalName: "Window",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Worker::Source::Worker::Register::Window",

		CanonicalName: "Window",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Worker::Test::Register.test::Deferred",

		CanonicalName: "Deferred",

		NewPath: None,

		Classification: "Test_Reviewed_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Worker::Test::Register.test::LoadOptions",

		CanonicalName: "LoadOptions",

		NewPath: None,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Worker::Test::Worker.test::Handler",

		CanonicalName: "Handler",

		NewPath: None,

		Classification: "Test_Reviewed_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Worker::Test::Worker.test::FakeCache",

		CanonicalName: "FakeCache",

		NewPath: None,

		Classification: "Test_Reviewed_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Worker::Test::Worker.test::FakeCaches",

		CanonicalName: "FakeCaches",

		NewPath: None,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Test::lanes::browser::UsageError",

		CanonicalName: "UsageError",

		NewPath: None,

		Classification: "Test_Reviewed_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Test::lanes::browser::CLIUsageError",

		CanonicalName: "CLIUsageError",

		NewPath: None,

		Classification: "Test_Reviewed_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Test::lib::browser-cdp::CdpConnection",

		CanonicalName: "CdpConnection",

		NewPath: None,

		Classification: "Test_Reviewed_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Test::lib::browser-repl::ReplClient",

		CanonicalName: "ReplClient",

		NewPath: None,

		Classification: "Test_Reviewed_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Test::lib::manifest::ManifestError",

		CanonicalName: "ManifestError",

		NewPath: None,

		Classification: "Test_Reviewed_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Test::run::UsageError",

		CanonicalName: "UsageError",

		NewPath: None,

		Classification: "Test_Reviewed_Signal",

		Dependencies: &[],

		Fields: &[],
	},
];
