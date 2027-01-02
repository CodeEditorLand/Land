//! # Carrier::Ontology::Migration::Manifest::Common: Element/Common (domain contracts and DTOs) declaration shard
//!
//! ## Contract
//!
//! - Static authored migration rows for first-party type declarations owned by
//!   Element/Common (domain contracts and DTOs).
//! - Rows are typed `CuratedEntry` values referencing classification groups
//!   in `Classification::GROUPS`.
//!
//! ## Limits
//!
//! - Data only; registry/validation live in Registry/Validation.
use super::super::CuratedEntry;

pub static CURATED: &[CuratedEntry::Struct] = &[
	CuratedEntry::Struct {
		ID: "Common::Bundle::AssetGraph::Model::Node",

		CanonicalName: "Node",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Bundle::AssetGraph::Model::Graph",

		CanonicalName: "Graph",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Graph",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Bundle::Manifest::Model::File::Struct",

		CanonicalName: "ModelFile",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Bundle::ResourceTable::Collect::Frontend_Root",

		CanonicalName: "Frontend_Root",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Bundle::ResourceTable::Materialize::Outcome",

		CanonicalName: "Outcome",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Bundle::ResourceTable::Model::Variant",

		CanonicalName: "Variant",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Bundle::ResourceTable::Model::Mode",

		CanonicalName: "Mode",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Bundle::ResourceTable::Model::Row",

		CanonicalName: "Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Bundle::ResourceTable::Model::Table",

		CanonicalName: "Table",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Telemetry::Configuration::Struct",

		CanonicalName: "TelemetryConfigurationRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Telemetry::EmitOTLPSpan::Endpoint::Scheme::Enum",

		CanonicalName: "EndpointSchemeEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Telemetry::EmitOTLPSpan::Endpoint::Struct",

		CanonicalName: "EmitOTLPSpanEndpoint",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Channel_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Telemetry::Schema::Privacy",

		CanonicalName: "Privacy",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Telemetry::Schema::Severity",

		CanonicalName: "Severity",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Telemetry::Schema::PropertyType",

		CanonicalName: "PropertyType",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Telemetry::Schema::EventKind",

		CanonicalName: "EventKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Telemetry::Schema::Refusal",

		CanonicalName: "Refusal",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Telemetry::Schema::Property",

		CanonicalName: "Property",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Field",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Telemetry::Schema::Event",

		CanonicalName: "Event",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Telemetry::Schema::Packed",

		CanonicalName: "Packed",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Telemetry::Tier::Enum",

		CanonicalName: "TelemetryTier",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Telemetry::Traceparent::Decoded::Struct",

		CanonicalName: "TraceparentDecoded",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Contract::CircuitBreaker::Configuration::Struct",

		CanonicalName: "CircuitBreakerConfigurationRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Contract::CircuitBreaker::Struct",

		CanonicalName: "ContractCircuitBreaker",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Contract::Manifest::Entry::Compact::Columns::Channel::Struct",

		CanonicalName: "ColumnsChannelRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Channel_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Contract::Manifest::Entry::Compact::Columns::Entry::Struct",

		CanonicalName: "ColumnsEntryRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Contract::Manifest::Entry::Policy::Backpressure::Struct",

		CanonicalName: "PolicyBackpressureRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Contract::Manifest::Entry::Policy::Cancellation::Struct",

		CanonicalName: "PolicyCancellationRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Contract::Manifest::Entry::Policy::Reconnect::Struct",

		CanonicalName: "PolicyReconnect",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Contract::Manifest::Entry::Reference::ChannelID::Struct",

		CanonicalName: "ReferenceChannelID",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Semantic_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Contract::Manifest::Entry::Reference::EffectClaimRef::Struct",

		CanonicalName: "ReferenceEffectClaimRef",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Relation_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Contract::Manifest::Entry::Reference::HandlerRef::Struct",

		CanonicalName: "ReferenceHandlerRef",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Relation_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Contract::Manifest::Entry::Reference::ProxyRef::Struct",

		CanonicalName: "ReferenceProxyRef",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Relation_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Contract::Manifest::Entry::Reference::ShapeRef::Struct",

		CanonicalName: "ReferenceShapeRef",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Relation_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Contract::Manifest::Entry::Row::Channel::Struct",

		CanonicalName: "RowChannelRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Channel_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Contract::Manifest::Entry::Row::Entry::Struct",

		CanonicalName: "RowEntryRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Contract::Manifest::Entry::Vocabulary::BackpressureMode::Enum",

		CanonicalName: "VocabularyBackpressureMode",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Contract::Manifest::Entry::Vocabulary::ChannelKind::Enum",

		CanonicalName: "VocabularyChannelKindEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Contract::Manifest::Entry::Vocabulary::Direction::Enum",

		CanonicalName: "VocabularyDirectionEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Contract::Manifest::Entry::Vocabulary::Kind::Enum",

		CanonicalName: "VocabularyKindEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Contract::Manifest::Entry::Vocabulary::Plane::Enum",

		CanonicalName: "VocabularyPlane",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Contract::Manifest::Entry::Vocabulary::ShapeSource::Enum",

		CanonicalName: "VocabularyShapeSource",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Contract::Manifest::Entry::Vocabulary::Wire::Enum",

		CanonicalName: "VocabularyWire",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Contract::Manifest::Lookup::Record::Struct",

		CanonicalName: "LookupRecordRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Contract::Retry::Configuration::Struct",

		CanonicalName: "RetryConfigurationRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Contract::Retry::Decision::Commit::Enum",

		CanonicalName: "DecisionCommit",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Contract::Retry::Decision::Effect::Enum",

		CanonicalName: "DecisionEffectEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Contract::Retry::Decision::Enum",

		CanonicalName: "RetryDecisionEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Contract::Retry::Enum",

		CanonicalName: "ContractRetry",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Contract::Strategy::Breaker::Enum",

		CanonicalName: "StrategyBreaker",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Contract::Strategy::Capabilities::Struct",

		CanonicalName: "StrategyCapabilities",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Contract::Strategy::Code::Enum",

		CanonicalName: "StrategyCodeEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Contract::Strategy::Metrics::Struct",

		CanonicalName: "StrategyMetricsRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Contract::Strategy::Trait",

		CanonicalName: "ContractStrategy",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Message::Config::Struct",

		CanonicalName: "MessageConfiguration",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Message::Context::Struct",

		CanonicalName: "MessageContextRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Context_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Message::Error::Struct",

		CanonicalName: "MessageErrorRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Signal_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Message::Request::Struct",

		CanonicalName: "MessageRequestRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Message::Response::Error::Struct",

		CanonicalName: "ResponseErrorRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Signal_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Message::Response::Struct",

		CanonicalName: "MessageResponseRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Message::Type::Default::Struct",

		CanonicalName: "TypeDefault",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Message::Type::Detector::Trait",

		CanonicalName: "TypeDetector",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Message::Type::Enum",

		CanonicalName: "TransportMessageEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Policy::TransportCarrier",

		CanonicalName: "TransportCarrier",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Policy::Framing",

		CanonicalName: "Framing",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Policy::EnvelopeKind",

		CanonicalName: "EnvelopeKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Policy::Correlation",

		CanonicalName: "Correlation",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Policy::Cancellation",

		CanonicalName: "Cancellation",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Policy::ErrorShape",

		CanonicalName: "ErrorShape",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Policy::Backpressure",

		CanonicalName: "Backpressure",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Policy::Coalescing",

		CanonicalName: "Coalescing",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Policy::FieldRole",

		CanonicalName: "FieldRole",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Policy::TransportCarrierPolicy",

		CanonicalName: "TransportCarrierPolicy",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Policy::EnvelopeField",

		CanonicalName: "EnvelopeField",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Field",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Policy::CoalescingPolicy",

		CanonicalName: "CoalescingPolicy",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Selection::Environment::BrowserCapabilities::Struct",

		CanonicalName: "EnvironmentBrowserCapabilities",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Selection::Environment::Constraints::Struct",

		CanonicalName: "EnvironmentConstraints",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Selection::Environment::Info::Struct",

		CanonicalName: "EnvironmentInfo",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Selection::Environment::PerformanceLevel::Enum",

		CanonicalName: "EnvironmentPerformanceLevel",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Selection::Environment::Platform::Enum",

		CanonicalName: "EnvironmentPlatformEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Selection::Environment::ReliabilityLevel::Enum",

		CanonicalName: "EnvironmentReliabilityLevel",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Selection::Environment::Requirement::Struct",

		CanonicalName: "EnvironmentRequirement",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Constraint_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Selection::Registry::Struct",

		CanonicalName: "SelectionRegistry",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Registry_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Selection::Registry::Test::MockIPC",

		CanonicalName: "MockIPC",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Selection::Registry::Test::MockTransport",

		CanonicalName: "MockTransport",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Selection::Selector::Admission::Enum",

		CanonicalName: "SelectorAdmission",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Selection::Selector::Struct",

		CanonicalName: "SelectionSelectorRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Time::Correlation::Generator::Trait",

		CanonicalName: "CorrelationGenerator",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Time::Correlation::UUID::Struct",

		CanonicalName: "CorrelationUUIDRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Semantic_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Time::Correlation::Type",

		CanonicalName: "TimeCorrelationType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Time::Timestamp::Generator::Trait",

		CanonicalName: "TimestampGeneratorTrait",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Time::Timestamp::System::Struct",

		CanonicalName: "TimestampSystem",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Time::Timestamp::Type",

		CanonicalName: "TimeTimestamp",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Authentication::DTO::Account::AuthenticationAccount::Struct",

		CanonicalName: "AccountAuthenticationAccount",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Authentication::DTO::Account::AuthenticationProviderOptions::Struct",

		CanonicalName: "AccountAuthenticationProviderOptions",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Authentication::DTO::Session::AuthenticationSession::Struct",

		CanonicalName: "SessionAuthenticationSession",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Authentication::DTO::Session::AuthenticationSessionChangeEvent::Struct",

		CanonicalName: "SessionAuthenticationSessionChangeEvent",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Authentication::DTO::Session::AuthenticationSessionOptions::Struct",

		CanonicalName: "SessionAuthenticationSessionOptions",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Authentication::Trait",

		CanonicalName: "ContractAuthentication",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Chat::DTO::Quota::ChatMappedEditsRequest::Struct",

		CanonicalName: "QuotaChatMappedEditsRequest",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Chat::DTO::Quota::ChatMappedEditsResult::Struct",

		CanonicalName: "QuotaChatMappedEditsResult",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Chat::DTO::Quota::ChatQuotaSnapshot::Struct",

		CanonicalName: "QuotaChatQuotaSnapshot",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Chat::DTO::Quota::ChatQuotaSnapshots::Struct",

		CanonicalName: "QuotaChatQuotaSnapshots",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Chat::DTO::Quota::ChatRateLimitSnapshot::Struct",

		CanonicalName: "QuotaChatRateLimitSnapshot",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Chat::DTO::Quota::RemoteAgentHost::Struct",

		CanonicalName: "QuotaRemoteAgentHost",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Chat::DTO::Resource::ChatCustomAgent::Struct",

		CanonicalName: "ResourceChatCustomAgent",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Chat::DTO::Resource::ChatHook::Struct",

		CanonicalName: "ResourceChatHook",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Chat::DTO::Resource::ChatInstruction::Struct",

		CanonicalName: "ResourceChatInstruction",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Chat::DTO::Resource::ChatPlugin::Struct",

		CanonicalName: "ResourceChatPlugin",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Chat::DTO::Resource::ChatResource::Struct",

		CanonicalName: "ResourceChatResource",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Chat::DTO::Resource::ChatSkill::Struct",

		CanonicalName: "ResourceChatSkill",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Chat::DTO::Resource::ChatSlashCommand::Struct",

		CanonicalName: "ResourceChatSlashCommand",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Chat::DTO::Resource::ChatStatusItem::Struct",

		CanonicalName: "ResourceChatStatusItem",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Chat::DTO::Session::ChatCopyKind::Enum",

		CanonicalName: "SessionChatCopyKind",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Chat::DTO::Session::ChatDebugEvent::Struct",

		CanonicalName: "SessionChatDebugEvent",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Chat::DTO::Session::ChatParticipant::Struct",

		CanonicalName: "SessionChatParticipant",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Chat::DTO::Session::ChatRequest::Struct",

		CanonicalName: "SessionChatRequest",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Chat::DTO::Session::ChatResponse::Struct",

		CanonicalName: "SessionChatResponse",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Chat::DTO::Session::ChatSession::Struct",

		CanonicalName: "SessionChatSession",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Chat::DTO::Session::ChatSessionItem::Struct",

		CanonicalName: "SessionChatSessionItem",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Chat::DTO::Session::ChatSessionStatus::Enum",

		CanonicalName: "SessionChatSessionStatus",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Command::Executor::Trait",

		CanonicalName: "CommandExecutor",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Comments::DTO::Content::Comment::Struct",

		CanonicalName: "ContentComment",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Comments::DTO::Content::CommentAuthorInformation::Struct",

		CanonicalName: "ContentCommentAuthorInformation",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Information_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Comments::DTO::Thread::CommentMode::Enum",

		CanonicalName: "ThreadCommentMode",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Comments::DTO::Thread::CommentThread::Struct",

		CanonicalName: "ThreadCommentThread",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Comments::DTO::Thread::CommentThreadApplicability::Enum",

		CanonicalName: "ThreadCommentThreadApplicability",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Comments::DTO::Thread::CommentThreadChangeEvent::Struct",

		CanonicalName: "ThreadCommentThreadChangeEvent",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Comments::DTO::Thread::CommentThreadCollapsibleState::Enum",

		CanonicalName: "ThreadCommentThreadCollapsibleState",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Comments::DTO::Thread::CommentThreadState::Enum",

		CanonicalName: "ThreadCommentThreadState",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Comments::DTO::Thread::CommentThreadUpdate::Struct",

		CanonicalName: "ThreadCommentThreadUpdate",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Comments::Trait",

		CanonicalName: "ContractComments",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Configuration::DTO::Initialization::Struct",

		CanonicalName: "DTOInitialization",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Configuration::DTO::InspectResult::Struct",

		CanonicalName: "DTOInspectResult",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Configuration::DTO::Overrides::Struct",

		CanonicalName: "DTOOverrides",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Configuration::DTO::ProviderScope::Enum",

		CanonicalName: "DTOProviderScope",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Configuration::DTO::Scope::Enum",

		CanonicalName: "DTOScopeEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Configuration::DTO::Update::Struct",

		CanonicalName: "DTOUpdateRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Configuration::Inspector::Trait",

		CanonicalName: "ConfigurationInspector",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Configuration::Provider::Trait",

		CanonicalName: "ConfigurationProvider",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Configuration::Update::Test::RecordingProvider",

		CanonicalName: "RecordingProvider",

		NewPath: None,

		Classification: "Test_Reviewed_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::CustomEditor::Trait",

		CanonicalName: "ContractCustomEditor",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Debug::DTO::Adapter::DebugAdapterDescriptor::Enum",

		CanonicalName: "AdapterDebugAdapterDescriptor",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Debug::DTO::Adapter::DebugAdapterExecutable::Struct",

		CanonicalName: "AdapterDebugAdapterExecutable",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Debug::DTO::Adapter::DebugAdapterNamedPipeServer::Struct",

		CanonicalName: "AdapterDebugAdapterNamedPipeServer",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Debug::DTO::Adapter::DebugAdapterServer::Struct",

		CanonicalName: "AdapterDebugAdapterServer",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Debug::DTO::Breakpoint::Breakpoint::Struct",

		CanonicalName: "BreakpointBreakpoint",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Debug::DTO::Breakpoint::BreakpointEntry::Struct",

		CanonicalName: "BreakpointBreakpointEntry",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Debug::DTO::Breakpoint::FunctionBreakpoint::Struct",

		CanonicalName: "BreakpointFunctionBreakpoint",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Debug::DTO::Breakpoint::SourceBreakpoint::Struct",

		CanonicalName: "BreakpointSourceBreakpoint",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Debug::DTO::Inspect::DebugScope::Struct",

		CanonicalName: "InspectDebugScope",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Scope_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Debug::DTO::Inspect::DebugStackFrame::Struct",

		CanonicalName: "InspectDebugStackFrame",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Debug::DTO::Inspect::DebugThread::Struct",

		CanonicalName: "InspectDebugThread",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Debug::DTO::Inspect::DebugVariable::Struct",

		CanonicalName: "InspectDebugVariable",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Debug::DTO::Session::DebugConfigurationProviderTriggerKind::Enum",

		CanonicalName: "SessionDebugConfigurationProviderTriggerKind",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Debug::DTO::Session::DebugConsoleMessage::Struct",

		CanonicalName: "SessionDebugConsoleMessage",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Debug::DTO::Session::DebugSession::Struct",

		CanonicalName: "SessionDebugSession",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Debug::DTO::Session::DebugSessionCustomEvent::Struct",

		CanonicalName: "SessionDebugSessionCustomEvent",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Debug::DTO::Session::DebugSessionOptions::Struct",

		CanonicalName: "SessionDebugSessionOptions",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Debug::Trait",

		CanonicalName: "ContractDebug",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Decoration::DTO::FileDecoration",

		CanonicalName: "FileDecoration",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Decoration::Trait",

		CanonicalName: "ContractDecoration",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Diagnostic::DTO::DiagnosticChangeEvent::Struct",

		CanonicalName: "DTODiagnosticChangeEvent",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Diagnostic::DTO::DiagnosticCollection::Struct",

		CanonicalName: "DTODiagnosticCollection",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Collection_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Diagnostic::DTO::MarkerData::Struct",

		CanonicalName: "DTOMarkerData",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Diagnostic::DTO::MarkerSeverity::Enum",

		CanonicalName: "DTOMarkerSeverity",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Diagnostic::Manager::Trait",

		CanonicalName: "DiagnosticManager",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Diagnostic::Manager::Test::RecordingProvider",

		CanonicalName: "RecordingProvider",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Document::DTO::ModelContentChange::Struct",

		CanonicalName: "DTOModelContentChange",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Document::DTO::TextDocumentInfo::Struct",

		CanonicalName: "DTOTextDocumentInfo",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Document::Provider::Trait",

		CanonicalName: "DocumentProviderTrait",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::ExtensionManagement::Trait",

		CanonicalName: "ContractExtensionManagement",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Disable::Policy::WitnessSubject",

		CanonicalName: "WitnessSubject",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Disable::Policy::WitnessRow",

		CanonicalName: "WitnessRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Domain::Agent::Directory::Type::Extra::Struct",

		CanonicalName: "TypeExtra",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Domain::Agent::Directory::Type::Row::Struct",

		CanonicalName: "TypeRowRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Domain::Agent::Directory::Type::Rule::Struct",

		CanonicalName: "TypeRuleRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Constraint_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Domain::EnvironmentDescriptor::Schema::Struct",

		CanonicalName: "EnvironmentDescriptorSchema",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Schema_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Domain::FeatureAvailability::Availability::Availability",

		CanonicalName: "Availability",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Domain::FeatureAvailability::Resolve::Resolution",

		CanonicalName: "Resolution",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Domain::FeatureAvailability::SelectProfile::Candidate",

		CanonicalName: "Candidate",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Domain::FeatureAvailability::SelectProfile::Selection",

		CanonicalName: "Selection",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Domain::LifecyclePhase::Row::Row",

		CanonicalName: "Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Domain::PlatformSignature::Graph::Row",

		CanonicalName: "Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Domain::PlatformSignature::Graph::PlatformSignature",

		CanonicalName: "PlatformSignature",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Domain::PlatformSignature::Kind::Enum",

		CanonicalName: "PlatformSignatureKindEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Domain::Probe::Environment::DebugServer::Mode::Enum",

		CanonicalName: "DebugServerModeEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Domain::Probe::Environment::Terminal::WindowsShape::WindowsRoot::Enum",

		CanonicalName: "WindowsShapeWindowsRoot",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Domain::Probe::Environment::Terminal::WindowsShape::WindowsShell::Struct",

		CanonicalName: "WindowsShapeWindowsShell",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Domain::Probe::Paths::ToolInstall::Shape::Kind::Enum",

		CanonicalName: "ShapeKindEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Domain::Probe::Paths::ToolInstall::Shape::Root::Struct",

		CanonicalName: "ShapeRootRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Domain::Profile::Layout::Row::Base",

		CanonicalName: "Base",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Domain::Profile::Layout::Row::Category",

		CanonicalName: "Category",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Domain::Profile::Layout::Row::Entry",

		CanonicalName: "Entry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Domain::Profile::Layout::Row::Row",

		CanonicalName: "Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Domain::Route::Routes::PolicyKind::Enum",

		CanonicalName: "Enum",

		NewPath: None,

		Classification: "Reviewed_MacroGenerated_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Domain::Route::Routes::Axes",

		CanonicalName: "Axes",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Domain::Route::Routes::Descriptor",

		CanonicalName: "Descriptor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Domain::Route::Routes::Named",

		CanonicalName: "Named",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Domain::Route::Routes::ExtraPreset",

		CanonicalName: "ExtraPreset",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Domain::Route::Routes::Shape",

		CanonicalName: "Shape",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Domain::Route::Routes::PresetRow",

		CanonicalName: "PresetRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Domain::RouteShell::Row::Row",

		CanonicalName: "Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Domain::TauriConfig::Row::Row",

		CanonicalName: "Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Domain::UpdateSignature::Graph::Row",

		CanonicalName: "Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Domain::UpdateSignature::Graph::UpdateSignature",

		CanonicalName: "UpdateSignature",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::EffectSmol::Function::Sleep::Clock",

		CanonicalName: "Clock",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::EffectSmol::Function::Timeout::Clock",

		CanonicalName: "Clock",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::EffectSmol::Function::Timeout::Timer",

		CanonicalName: "Timer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::EffectSmol::Type::Async::Type",

		CanonicalName: "TypeAsyncType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::EffectSmol::Type::AsyncErr::Type",

		CanonicalName: "AsyncError",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::EffectSmol::Type::AsyncOk::Type",

		CanonicalName: "TypeAsyncOk",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::EffectSmol::Async",

		CanonicalName: "Async",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Endpoint::Error::Enum",

		CanonicalName: "EndpointErrorEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Endpoint::Error::Error",

		CanonicalName: "Error",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Endpoint::Row::Row",

		CanonicalName: "Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Errors::Type::NotFoundError::Type",

		CanonicalName: "TypeNotFoundError",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Signal_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Errors::Type::StateLockPoisoned::Type",

		CanonicalName: "TypeStateLockPoisoned",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Errors::Type::Tagged::Type",

		CanonicalName: "TypeTagged",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Errors::Type::TimeoutError::Type",

		CanonicalName: "TypeTimeoutError",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Signal_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Errors::Type::UnhandledError::Type",

		CanonicalName: "TypeUnhandledError",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Signal_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::ObjectOwnership::Disposal::Enum",

		CanonicalName: "ObjectOwnershipDisposalEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::ObjectOwnership::Family::Enum",

		CanonicalName: "ObjectOwnershipFamilyEnumType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::ObjectOwnership::IDShape::Enum",

		CanonicalName: "ObjectOwnershipIDShapeEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::ObjectOwnership::OwnerRole::Enum",

		CanonicalName: "ObjectOwnershipOwnerRoleEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::ObjectOwnership::Registration::Enum",

		CanonicalName: "ObjectOwnershipRegistrationEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::ObjectOwnership::Row::Runtime_Registry",

		CanonicalName: "Runtime_Registry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::ObjectOwnership::Row::Row",

		CanonicalName: "Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Provider::Registration::Key_Kind",

		CanonicalName: "Key_Kind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Provider::Registration::Row",

		CanonicalName: "Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Provider::Registration::Family",

		CanonicalName: "Family",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Provider::Registration::Row#2",

		CanonicalName: "Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Provider::Registration::Provider_Registration",

		CanonicalName: "Provider_Registration",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Provider::Registration::ObjectOwnershipEntry",

		CanonicalName: "ObjectOwnershipEntry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Provider::Registration::ObjectOwnershipRejection",

		CanonicalName: "ObjectOwnershipRejection",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::PubSub::Interface::PubSub::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Ref::Interface::Ref::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Relation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Runtime::Boundary::Report::Summary::Struct",

		CanonicalName: "ReportSummaryRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Runtime::DTO::Struct",

		CanonicalName: "RuntimeDTO",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Runtime::Effect::Action::Once::Test::ConsumesItsPayload::Payload",

		CanonicalName: "Payload",

		NewPath: None,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Runtime::Effect::Action::Once::Struct",

		CanonicalName: "ActionOnce",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Runtime::Effect::Action::Struct",

		CanonicalName: "EffectActionRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Runtime::Effect::Ledger::Kind",

		CanonicalName: "Kind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Runtime::Effect::Ledger::Entry",

		CanonicalName: "Entry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Runtime::Effect::Ledger::State",

		CanonicalName: "State",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Runtime::Effect::RunTime::Trait",

		CanonicalName: "EffectRunTime",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Runtime::Environment::Has::Trait",

		CanonicalName: "EnvironmentHas",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Runtime::Environment::Requires::Trait",

		CanonicalName: "EnvironmentRequires",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Runtime::Environment::Values::DTO::LogLevel::Enum",

		CanonicalName: "DTOLogLevel",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Runtime::Environment::Values::DTO::TelemetryConfiguration::Struct",

		CanonicalName: "DTOTelemetryConfigurationRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Runtime::Environment::Values::DTO::UIKind::Enum",

		CanonicalName: "DTOUIKind",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Runtime::Environment::Values::Trait",

		CanonicalName: "EnvironmentValues",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Runtime::Environment::Trait",

		CanonicalName: "RuntimeEnvironment",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Runtime::Error::Common::Enum",

		CanonicalName: "ErrorCommon",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Runtime::Surface::Identity::Kind::Enum",

		CanonicalName: "IdentityKindEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::ServiceContainer::Interface::Layer::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::ServiceContainer::Interface::ServiceContainer::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::ServiceContainer::Type::Entry::Type",

		CanonicalName: "TypeEntryType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::ServiceContainer::Type::ServiceFactory::Type",

		CanonicalName: "TypeServiceFactory",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::ServiceContainer::Type::ServiceToken::Type",

		CanonicalName: "TypeServiceTokenType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Property_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Project::SourceControlManagement::DTO::Create::Struct",

		CanonicalName: "DTOCreate",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Project::SourceControlManagement::DTO::Group::Struct",

		CanonicalName: "DTOGroup",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Group_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Project::SourceControlManagement::DTO::GroupUpdate::Struct",

		CanonicalName: "DTOGroupUpdate",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Project::SourceControlManagement::DTO::InputBox::Struct",

		CanonicalName: "DTOInputBoxRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Project::SourceControlManagement::DTO::Provider::Struct",

		CanonicalName: "DTOProviderRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Project::SourceControlManagement::DTO::QuickDiff::QuickDiffProvider::Struct",

		CanonicalName: "QuickDiffQuickDiffProvider",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Project::SourceControlManagement::DTO::QuickDiff::QuickDiffState::Struct",

		CanonicalName: "QuickDiffQuickDiffState",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Project::SourceControlManagement::DTO::Resource::Struct",

		CanonicalName: "DTOResource",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Project::SourceControlManagement::DTO::Update::Struct",

		CanonicalName: "DTOUpdateRowType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Project::SourceControlManagement::Provider::Trait",

		CanonicalName: "SourceControlManagementProviderTrait",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Project::Storage::DTO::StorageChangeEvent::Struct",

		CanonicalName: "DTOStorageChangeEvent",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Project::Storage::DTO::StorageEntry::Struct",

		CanonicalName: "DTOStorageEntry",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Project::Storage::Provider::Trait",

		CanonicalName: "StorageProviderTrait",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Project::Synchronization::Trait",

		CanonicalName: "ProjectSynchronization",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Project::Tasks::DTO::Execution::Task::Struct",

		CanonicalName: "ExecutionTaskRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Project::Tasks::DTO::Execution::TaskExecution::Struct",

		CanonicalName: "ExecutionTaskExecution",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Project::Tasks::DTO::Execution::TaskProcess::Struct",

		CanonicalName: "ExecutionTaskProcess",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Project::Tasks::DTO::Option::TaskPanelKind::Enum",

		CanonicalName: "OptionTaskPanelKind",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Project::Tasks::DTO::Option::TaskPresentationOptions::Struct",

		CanonicalName: "OptionTaskPresentationOptions",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Project::Tasks::DTO::Option::TaskRevealKind::Enum",

		CanonicalName: "OptionTaskRevealKind",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Project::Tasks::DTO::Option::TaskRunOn::Enum",

		CanonicalName: "OptionTaskRunOn",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Project::Tasks::DTO::Option::TaskScope::Enum",

		CanonicalName: "OptionTaskScope",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Project::Tasks::Trait",

		CanonicalName: "ProjectTasks",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Project::Workspace::DTO::FileEvent::FileCreateEvent::Struct",

		CanonicalName: "FileEventFileCreateEvent",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Project::Workspace::DTO::FileEvent::FileDeleteEvent::Struct",

		CanonicalName: "FileEventFileDeleteEvent",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Project::Workspace::DTO::FileEvent::FileRenameEvent::Struct",

		CanonicalName: "FileEventFileRenameEvent",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Project::Workspace::DTO::FileEvent::FileRenamePair::Struct",

		CanonicalName: "FileEventFileRenamePair",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Project::Workspace::DTO::Folder::RemoteExecServer::Struct",

		CanonicalName: "FolderRemoteExecServer",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Project::Workspace::DTO::Folder::WorkspaceEditUndoStep::Struct",

		CanonicalName: "FolderWorkspaceEditUndoStep",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Project::Workspace::DTO::Folder::WorkspaceFolder::Struct",

		CanonicalName: "FolderWorkspaceFolder",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Project::Workspace::DTO::Folder::WorkspaceFolderRef::Struct",

		CanonicalName: "FolderWorkspaceFolderRef",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Relation_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Project::Workspace::DTO::Folder::WorkspaceFoldersChangeEvent::Struct",

		CanonicalName: "FolderWorkspaceFoldersChangeEvent",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Project::Workspace::DTO::Match::CaptureGroup::Struct",

		CanonicalName: "MatchCaptureGroup",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Group_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Project::Workspace::DTO::Match::ColumnRange::Struct",

		CanonicalName: "MatchColumnRange",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Project::Workspace::DTO::Match::FileMatch::Struct",

		CanonicalName: "MatchFileMatch",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Project::Workspace::DTO::Match::TextMatch::Struct",

		CanonicalName: "MatchTextMatch",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Project::Workspace::DTO::Match::TextSearchRequestOptions::Struct",

		CanonicalName: "MatchTextSearchRequestOptions",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Project::Workspace::DTO::Search::ExcludeSettingOptions::Enum",

		CanonicalName: "SearchExcludeSettingOptions",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Project::Workspace::DTO::Search::FileSearchOptions::Struct",

		CanonicalName: "SearchFileSearchOptions",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Project::Workspace::DTO::Search::FileSearchQuery::Struct",

		CanonicalName: "SearchFileSearchQuery",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Project::Workspace::DTO::Search::FindFiles2Options::Struct",

		CanonicalName: "SearchFindFiles2Options",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Project::Workspace::DTO::Search::SearchOptions::Struct",

		CanonicalName: "SearchSearchOptions",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Project::Workspace::DTO::Search::TextSearchComplete::Struct",

		CanonicalName: "SearchTextSearchComplete",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Project::Workspace::DTO::Search::TextSearchOptions::Struct",

		CanonicalName: "SearchTextSearchOptions",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Project::Workspace::DTO::Search::TextSearchPreviewOptions::Struct",

		CanonicalName: "SearchTextSearchPreviewOptions",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Project::Workspace::DTO::Search::TextSearchQuery::Struct",

		CanonicalName: "SearchTextSearchQuery",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Project::Workspace::DTO::Search::TextSearchResult::Struct",

		CanonicalName: "SearchTextSearchResult",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Project::Workspace::DTO::TextDiff::TextDiffChange::Struct",

		CanonicalName: "TextDiffTextDiffChange",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Project::Workspace::DTO::TextDiff::TextDiffComplete::Struct",

		CanonicalName: "TextDiffTextDiffComplete",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Project::Workspace::DTO::TextDiff::TextDiffInnerChange::Struct",

		CanonicalName: "TextDiffTextDiffInnerChange",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Project::Workspace::DTO::TextDiff::TextDiffMove::Struct",

		CanonicalName: "TextDiffTextDiffMove",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Project::Workspace::DTO::TextDiff::TextDiffOptions::Struct",

		CanonicalName: "TextDiffTextDiffOptions",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Project::Workspace::DTO::TextDiff::TextDiffResponse::Struct",

		CanonicalName: "TextDiffTextDiffResponse",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Project::Workspace::EditApplier::Trait",

		CanonicalName: "WorkspaceEditApplier",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Project::Workspace::Provider::Trait",

		CanonicalName: "WorkspaceProviderTrait",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Quality::Testing::DTO::Item::TestCoverageCount::Struct",

		CanonicalName: "ItemTestCoverageCount",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Quality::Testing::DTO::Item::TestItem::Struct",

		CanonicalName: "ItemTestItem",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Quality::Testing::DTO::Item::TestMessage::Struct",

		CanonicalName: "ItemTestMessage",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Quality::Testing::DTO::Item::TestMessageStackFrame::Struct",

		CanonicalName: "ItemTestMessageStackFrame",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Quality::Testing::DTO::Item::TestResultState::Enum",

		CanonicalName: "ItemTestResultState",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Quality::Testing::DTO::Item::TestRunProfileKind::Enum",

		CanonicalName: "ItemTestRunProfileKind",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Quality::Testing::DTO::Item::TestRunRequest::Struct",

		CanonicalName: "ItemTestRunRequest",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Quality::Testing::DTO::Run::TestResult::Struct",

		CanonicalName: "RunTestResult",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Quality::Testing::DTO::Run::TestRun::Struct",

		CanonicalName: "RunTestRun",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Quality::Testing::Trait",

		CanonicalName: "QualityTesting",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Surface::StatusBar::DTO::Struct",

		CanonicalName: "StatusBarDTORow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Surface::StatusBar::Provider::Trait",

		CanonicalName: "StatusBarProviderTrait",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Surface::Terminal::Provider::Trait",

		CanonicalName: "TerminalProviderTrait",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Surface::Terminal::ShellIntegration::DTO::ShellExecution::Struct",

		CanonicalName: "DTOShellExecution",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Surface::Terminal::ShellIntegration::DTO::ShellIntegration::Struct",

		CanonicalName: "DTOShellIntegration",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Surface::Terminal::ShellIntegration::DTO::TerminalShellType::Enum",

		CanonicalName: "DTOTerminalShellType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Surface::Terminal::ShellIntegration::Trait",

		CanonicalName: "TerminalShellIntegrationTrait",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Surface::TreeView::DTO::Item::Struct",

		CanonicalName: "DTOItemRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Surface::TreeView::DTO::Options::Struct",

		CanonicalName: "DTOOptionsRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Surface::TreeView::Provider::Trait",

		CanonicalName: "TreeViewProviderTrait",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Surface::URIHandler::Trait",

		CanonicalName: "SurfaceURIHandler",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Surface::UserInterface::DTO::Dialog::Struct",

		CanonicalName: "DTODialog",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Surface::UserInterface::DTO::FileFilter::Struct",

		CanonicalName: "DTOFileFilter",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Surface::UserInterface::DTO::InputBox::Struct",

		CanonicalName: "DTOInputBoxRowType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Surface::UserInterface::DTO::Message::Struct",

		CanonicalName: "DTOMessageRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Surface::UserInterface::DTO::OpenDialog::Struct",

		CanonicalName: "DTOOpenDialog",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Surface::UserInterface::DTO::QuickPick::Struct",

		CanonicalName: "DTOQuickPick",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Surface::UserInterface::DTO::QuickPickItem::Struct",

		CanonicalName: "DTOQuickPickItem",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Surface::UserInterface::DTO::SaveDialog::Struct",

		CanonicalName: "DTOSaveDialog",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Surface::UserInterface::DTO::Severity::Enum",

		CanonicalName: "DTOSeverityEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Surface::UserInterface::Provider::Trait",

		CanonicalName: "UserInterfaceProviderTrait",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Surface::Webview::DTO::Struct",

		CanonicalName: "WebviewDTORow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Surface::Webview::Provider::Trait",

		CanonicalName: "WebviewProviderTrait",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Surface::Window::DTO::Editor::TextEditor::Struct",

		CanonicalName: "EditorTextEditor",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Surface::Window::DTO::Editor::TextEditorRevealType::Enum",

		CanonicalName: "EditorTextEditorRevealType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Surface::Window::DTO::Editor::TextEditorSelectionChangeKind::Enum",

		CanonicalName: "EditorTextEditorSelectionChangeKind",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Surface::Window::DTO::Link::LinkPresentationChanges::Struct",

		CanonicalName: "LinkLinkPresentationChanges",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Surface::Window::DTO::Link::LinkPresentationData::Struct",

		CanonicalName: "LinkLinkPresentationData",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Surface::Window::DTO::Link::LinkPresentationRule::Struct",

		CanonicalName: "LinkLinkPresentationRule",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Constraint_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Surface::Window::DTO::Link::LinkPresentationStatus::Struct",

		CanonicalName: "LinkLinkPresentationStatus",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Surface::Window::DTO::Session::BrowserTab::Struct",

		CanonicalName: "SessionBrowserTab",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Surface::Window::DTO::Session::InputBoxSession::Struct",

		CanonicalName: "SessionInputBoxSession",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Surface::Window::DTO::Session::QuickPickSession::Struct",

		CanonicalName: "SessionQuickPickSession",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Surface::Window::DTO::Share::ProfileContentHandler::Struct",

		CanonicalName: "ShareProfileContentHandler",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Surface::Window::DTO::Share::ShareableItem::Struct",

		CanonicalName: "ShareShareableItem",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Surface::Window::DTO::Share::ShareProvider::Struct",

		CanonicalName: "ShareShareProvider",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Surface::Window::DTO::State::ColorTheme::Struct",

		CanonicalName: "StateColorTheme",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Surface::Window::DTO::State::ColorThemeKind::Enum",

		CanonicalName: "StateColorThemeKind",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Surface::Window::DTO::State::WindowState::Struct",

		CanonicalName: "StateWindowState",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Surface::Window::DTO::State::WindowStateSnapshot::Struct",

		CanonicalName: "StateWindowStateSnapshot",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Surface::Window::DTO::Tab::Tab::Struct",

		CanonicalName: "TabTab",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Surface::Window::DTO::Tab::TabGroup::Struct",

		CanonicalName: "TabTabGroup",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Group_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Surface::Window::DTO::Tab::TabGroups::Struct",

		CanonicalName: "TabTabGroups",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Surface::Window::DTO::Tab::TabInputKind::Enum",

		CanonicalName: "TabTabInputKind",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Services::Surface::Window::Trait",

		CanonicalName: "SurfaceWindow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Terminal::DefaultStep::Row",

		CanonicalName: "Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Terminal::DefaultStep::Kind",

		CanonicalName: "Kind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Terminal::Environment::Row",

		CanonicalName: "Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Terminal::Environment::Kind",

		CanonicalName: "Kind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Terminal::Environment::Layer",

		CanonicalName: "Layer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Environment",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Terminal::Environment::Merged",

		CanonicalName: "Merged",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Environment",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Terminal::OSC::Row",

		CanonicalName: "Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Terminal::OSC::Protocol",

		CanonicalName: "Protocol",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Terminal::OSC::Action",

		CanonicalName: "Action",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Terminal::OSC::Nonce",

		CanonicalName: "Nonce",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Terminal::Persistence::Row",

		CanonicalName: "Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Terminal::Persistence::Kind",

		CanonicalName: "Kind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Terminal::Persistence::ValueType",

		CanonicalName: "ValueType",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Terminal::Platform::Enum",

		CanonicalName: "TerminalPlatformEnumType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Terminal::Profile::Row",

		CanonicalName: "Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Terminal::Profile::Source",

		CanonicalName: "Source",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Terminal::PTY::Row",

		CanonicalName: "Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Terminal::PTY::Status",

		CanonicalName: "Status",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Terminal::Resolve::Probe",

		CanonicalName: "Probe",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Terminal::Resolve::Resolved",

		CanonicalName: "Resolved",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Terminal::Shell::Row",

		CanonicalName: "Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Terminal::Shell::Family",

		CanonicalName: "Family",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Terminal::Shell::LandType",

		CanonicalName: "LandType",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Terminal::Shell::InjectionKind",

		CanonicalName: "InjectionKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Terminal::Shell::Integration",

		CanonicalName: "Integration",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Terminal::Test::FakeProbe",

		CanonicalName: "FakeProbe",

		NewPath: None,

		Classification: "Test_Reviewed_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Terminal::Validate::Error",

		CanonicalName: "Error",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::URI::Scheme::Capability::Enum",

		CanonicalName: "SchemeCapabilityEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::URI::Scheme::Error::Enum",

		CanonicalName: "SchemeErrorEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::URI::Scheme::Error::Error",

		CanonicalName: "Error",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::URI::Scheme::Resolve::Resolved",

		CanonicalName: "Resolved",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::URI::Scheme::Row::Row",

		CanonicalName: "Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::URI::Scheme::Row::Family",

		CanonicalName: "Family",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::URI::Scheme::Row::Match",

		CanonicalName: "Match",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::URI::Scheme::Row::Authority",

		CanonicalName: "Authority",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::URI::Scheme::Row::PathRule",

		CanonicalName: "PathRule",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::URI::Scheme::Row::Navigation",

		CanonicalName: "Navigation",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Value::Converter::Field::Struct",

		CanonicalName: "ConverterFieldRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Field_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Value::Converter::Kind::Enum",

		CanonicalName: "ConverterKindEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Value::Converter::Row::Struct",

		CanonicalName: "ConverterRowRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Value::Converter::Transform::Enum",

		CanonicalName: "ConverterTransform",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Vocabulary::Entry::Entry",

		CanonicalName: "Entry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Vocabulary::View::View",

		CanonicalName: "View",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Workbench::FileSystem::Contract::DTO::Stat::Mapping::Loss",

		CanonicalName: "Loss",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Relation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Workbench::FileSystem::Contract::DTO::Stat::Mapping::Field",

		CanonicalName: "Field",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Field",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Workbench::FileSystem::Contract::DTO::Stat::Struct",

		CanonicalName: "DTOStat",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Workbench::FileSystem::Contract::DTO::Type::Bits::Record::Struct",

		CanonicalName: "BitsRecordRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Workbench::FileSystem::Contract::DTO::Type::Enum",

		CanonicalName: "ContractDTOEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Workbench::FileSystem::Contract::Provider::Trait",

		CanonicalName: "ContractProviderTrait",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Workbench::FileSystem::Contract::Reader::Trait",

		CanonicalName: "ContractReader",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Workbench::FileSystem::Contract::Watcher::Event::Struct",

		CanonicalName: "WatcherEventRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Workbench::FileSystem::Contract::Watcher::EventKind::Enum",

		CanonicalName: "WatcherEventKindEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Workbench::FileSystem::Contract::Watcher::Trait",

		CanonicalName: "ContractWatcher",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Workbench::FileSystem::Contract::Writer::Trait",

		CanonicalName: "ContractWriter",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Workbench::IPC::Channel::Priority::Enum",

		CanonicalName: "ChannelPriorityEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Workbench::IPC::DTO::HealthStatus::SeverityLevel::Enum",

		CanonicalName: "HealthStatusSeverityLevel",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Workbench::IPC::DTO::MessageType::MessagePriority::Enum",

		CanonicalName: "Enum",

		NewPath: None,

		Classification: "Reviewed_MacroGenerated_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Workbench::IPC::Origin::Origin",

		CanonicalName: "Origin",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Workbench::IPC::Provider::Trait",

		CanonicalName: "IPCProviderTrait",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Workbench::Keybinding::Trait",

		CanonicalName: "WorkbenchKeybinding",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Workbench::LanguageFeature::Contract::DTO::CompletionContext::Struct",

		CanonicalName: "DTOCompletionContext",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Context_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Workbench::LanguageFeature::Contract::DTO::CompletionContext::TriggerKind::Enum",

		CanonicalName: "CompletionContextTriggerKind",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Workbench::LanguageFeature::Contract::DTO::CompletionItem::Struct",

		CanonicalName: "DTOCompletionItem",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Workbench::LanguageFeature::Contract::DTO::CompletionList::Struct",

		CanonicalName: "DTOCompletionList",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Collection_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Workbench::LanguageFeature::Contract::DTO::HoverResult::Struct",

		CanonicalName: "DTOHoverResult",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Workbench::LanguageFeature::Contract::DTO::LanguageStatusItem::LanguageStatusSeverity::Enum",

		CanonicalName: "LanguageStatusItemLanguageStatusSeverity",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Workbench::LanguageFeature::Contract::DTO::LanguageStatusItem::Struct",

		CanonicalName: "DTOLanguageStatusItem",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Workbench::LanguageFeature::Contract::DTO::Location::Struct",

		CanonicalName: "DTOLocation",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Workbench::LanguageFeature::Contract::DTO::MarkdownString::Struct",

		CanonicalName: "DTOMarkdownString",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Workbench::LanguageFeature::Contract::DTO::Position::Struct",

		CanonicalName: "DTOPosition",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Workbench::LanguageFeature::Contract::DTO::ProviderType::Enum",

		CanonicalName: "DTOProviderType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Workbench::LanguageFeature::Contract::DTO::Range::Struct",

		CanonicalName: "DTORange",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Workbench::LanguageFeature::Contract::DTO::SyntaxHighlighting::SyntaxHighlightingTokenFontStyle::Enum",

		CanonicalName: "SyntaxHighlightingSyntaxHighlightingTokenFontStyle",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Workbench::LanguageFeature::Contract::DTO::SyntaxHighlighting::Token::Struct",

		CanonicalName: "SyntaxHighlightingToken",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Property_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Workbench::LanguageFeature::Contract::DTO::SyntaxHighlighting::Struct",

		CanonicalName: "DTOSyntaxHighlighting",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Workbench::LanguageFeature::Contract::DTO::TextEdit::Struct",

		CanonicalName: "DTOTextEdit",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Workbench::LanguageFeature::Contract::Registry::Trait",

		CanonicalName: "ContractRegistryTrait",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Workbench::LanguageModel::DTO::Chat::LanguageModelChatMessage::Struct",

		CanonicalName: "ChatLanguageModelChatMessage",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Workbench::LanguageModel::DTO::Chat::LanguageModelChatMessageRole::Enum",

		CanonicalName: "ChatLanguageModelChatMessageRole",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Workbench::LanguageModel::DTO::Chat::LanguageModelChatTool::Struct",

		CanonicalName: "ChatLanguageModelChatTool",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Workbench::LanguageModel::DTO::Chat::LanguageModelToolCall::Struct",

		CanonicalName: "ChatLanguageModelToolCall",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Workbench::LanguageModel::DTO::Chat::LanguageModelToolResult::Struct",

		CanonicalName: "ChatLanguageModelToolResult",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Workbench::LanguageModel::DTO::Tool::LanguageModelProxy::Struct",

		CanonicalName: "ToolLanguageModelProxy",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Workbench::LanguageModel::DTO::Tool::LanguageModelToolDefinition::Struct",

		CanonicalName: "ToolLanguageModelToolDefinition",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Workbench::LanguageModel::DTO::Tool::LanguageModelToolInformation::Struct",

		CanonicalName: "ToolLanguageModelToolInformation",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Information_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Workbench::LanguageModel::DTO::Tool::MCPHTTPServerDefinition::Struct",

		CanonicalName: "ToolMCPHTTPServerDefinition",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Workbench::LanguageModel::DTO::Tool::MCPStdioServerDefinition::Struct",

		CanonicalName: "ToolMCPStdioServerDefinition",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Workbench::Localization::DTO::Bundle::Struct",

		CanonicalName: "DTOBundle",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Group_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Workbench::Localization::DTO::Locale::Struct",

		CanonicalName: "DTOLocale",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Semantic_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Workbench::Localization::Language::Language_Environment",

		CanonicalName: "Language_Environment",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Environment",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Workbench::Localization::Resolver::Extension_Bundle_Plan",

		CanonicalName: "Extension_Bundle_Plan",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Workbench::Localization::Trait",

		CanonicalName: "WorkbenchLocalization",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Workbench::Notebook::DTO::Cell::NotebookCell::Struct",

		CanonicalName: "CellNotebookCell",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Workbench::Notebook::DTO::Cell::NotebookCellData::Struct",

		CanonicalName: "CellNotebookCellData",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Workbench::Notebook::DTO::Cell::NotebookCellExecutionState::Enum",

		CanonicalName: "CellNotebookCellExecutionState",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Workbench::Notebook::DTO::Cell::NotebookCellKind::Enum",

		CanonicalName: "CellNotebookCellKind",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Workbench::Notebook::DTO::Cell::NotebookCellOutput::Struct",

		CanonicalName: "CellNotebookCellOutput",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Workbench::Notebook::DTO::Cell::NotebookCellOutputItem::Struct",

		CanonicalName: "CellNotebookCellOutputItem",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Workbench::Notebook::DTO::Document::NotebookControllerAffinity::Enum",

		CanonicalName: "DocumentNotebookControllerAffinity",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Workbench::Notebook::DTO::Document::NotebookData::Struct",

		CanonicalName: "DocumentNotebookData",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Workbench::Notebook::DTO::Document::NotebookDocument::Struct",

		CanonicalName: "DocumentNotebookDocument",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Workbench::Notebook::DTO::Document::NotebookRange::Struct",

		CanonicalName: "DocumentNotebookRange",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Workbench::Notebook::Trait",

		CanonicalName: "WorkbenchNotebook",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Workbench::Output::Manager::Trait",

		CanonicalName: "OutputManagerTrait",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Workbench::Progress::DTO::ProgressLocation::Enum",

		CanonicalName: "DTOProgressLocation",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Workbench::Progress::DTO::ProgressOptions::Struct",

		CanonicalName: "DTOProgressOptions",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Workbench::Progress::Trait",

		CanonicalName: "WorkbenchProgress",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Workbench::Search::Trait",

		CanonicalName: "WorkbenchSearch",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Workbench::Secret::Provider::Trait",

		CanonicalName: "SecretProviderTrait",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Test::TypeSystem::Support::ProbeKind",

		CanonicalName: "ProbeKind",

		NewPath: None,

		Classification: "Test_Reviewed_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Test::TypeSystem::Support::ProbeBody",

		CanonicalName: "ProbeBody",

		NewPath: None,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::tests::Boundary.test::JSONValue",

		CanonicalName: "JSONValue",

		NewPath: None,

		Classification: "Test_Reviewed_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::tests::Boundary.test::Instance",

		CanonicalName: "Instance",

		NewPath: None,

		Classification: "Test_Reviewed_Instance",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::tests::Clock.test::FakeTarget",

		CanonicalName: "FakeTarget",

		NewPath: None,

		Classification: "Test_Reviewed_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::tests::CoordinateReadiness.test::FakeTarget",

		CanonicalName: "FakeTarget",

		NewPath: None,

		Classification: "Test_Reviewed_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::tests::EffectSmol.test::ServiceToken",

		CanonicalName: "ServiceToken",

		NewPath: None,

		Classification: "Test_Reviewed_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::tests::IdentityDigest.test::CorrelationID",

		CanonicalName: "CorrelationID",

		NewPath: None,

		Classification: "Test_Reviewed_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::tests::IdentityDigest.test::RequestID",

		CanonicalName: "RequestID",

		NewPath: None,

		Classification: "Test_Reviewed_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::tests::IdentityDigest.test::RunID",

		CanonicalName: "RunID",

		NewPath: None,

		Classification: "Test_Reviewed_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::tests::IdentityDigest.test::SessionID",

		CanonicalName: "SessionID",

		NewPath: None,

		Classification: "Test_Reviewed_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::Boundary::JSONValue",

		CanonicalName: "JSONValue",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::Boundary::BoundaryUnknownFieldPolicy",

		CanonicalName: "BoundaryUnknownFieldPolicy",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::Boundary::BoundaryLimit",

		CanonicalName: "BoundaryLimit",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::Boundary::BoundaryErrorCode",

		CanonicalName: "BoundaryErrorCode",

		NewPath: None,

		Classification: "Reviewed_Unchanged_BoundaryContainer",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::Boundary::BoundaryDiagnostic",

		CanonicalName: "BoundaryDiagnostic",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::Boundary::BoundaryError",

		CanonicalName: "BoundaryError",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::Boundary::BoundaryDecodeResult",

		CanonicalName: "BoundaryDecodeResult",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::Clock::ClockTimerHandle",

		CanonicalName: "ClockTimerHandle",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::Clock::Clock",

		CanonicalName: "Clock",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::Clock::ManualClock",

		CanonicalName: "ManualClock",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::Clock::Timer",

		CanonicalName: "Timer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::Clock::SleepOutcome",

		CanonicalName: "SleepOutcome",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::Clock::TimeoutOutcome",

		CanonicalName: "TimeoutOutcome",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::Clock::RetryOptions",

		CanonicalName: "RetryOptions",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::Clock::RetryOutcome",

		CanonicalName: "RetryOutcome",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::Clock::Debounce",

		CanonicalName: "Debounce",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::Clock::Entry",

		CanonicalName: "Entry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::Container::ContainerSlots",

		CanonicalName: "ContainerSlots",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::Container::ContainerRegistry",

		CanonicalName: "ContainerRegistry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::Container::MutableContainerGraph",

		CanonicalName: "MutableContainerGraph",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Graph",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::Container::ContainerValidation",

		CanonicalName: "ContainerValidation",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::CoordinateReadiness::Clock",

		CanonicalName: "Clock",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::CoordinateReadiness::ReadinessEventTarget",

		CanonicalName: "ReadinessEventTarget",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::CoordinateReadiness::SequencedEventTarget",

		CanonicalName: "SequencedEventTarget",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::CoordinateReadiness::ReadinessOverflow",

		CanonicalName: "ReadinessOverflow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::CoordinateReadiness::ReadinessApply",

		CanonicalName: "ReadinessApply",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::CoordinateReadiness::ReadinessGateStatsBody",

		CanonicalName: "ReadinessGateStatsBody",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::CoordinateReadiness::ReadinessGateStatsKind",

		CanonicalName: "ReadinessGateStatsKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::CoordinateReadiness::ReadinessGateStats",

		CanonicalName: "ReadinessGateStats",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::CoordinateReadiness::ReadinessGateOptions",

		CanonicalName: "ReadinessGateOptions",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::CoordinateReadiness::ReadinessGate",

		CanonicalName: "ReadinessGate",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::CoordinateReadiness::Entry",

		CanonicalName: "Entry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::CoordinateReadiness::ReadinessWaitOptions",

		CanonicalName: "ReadinessWaitOptions",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::CoordinateReadiness::EventSequencerStatsBody",

		CanonicalName: "EventSequencerStatsBody",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::CoordinateReadiness::EventSequencerStatsKind",

		CanonicalName: "EventSequencerStatsKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::CoordinateReadiness::EventSequencerStats",

		CanonicalName: "EventSequencerStats",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::CoordinateReadiness::EventSequencerOptions",

		CanonicalName: "EventSequencerOptions",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::CoordinateReadiness::EventSequencer",

		CanonicalName: "EventSequencer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::DecodeStorageValue::StorageValue",

		CanonicalName: "StorageValue",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::DiagnosticRegistry::Constants::DiagnosticSeverity",

		CanonicalName: "DiagnosticSeverity",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::DiagnosticRegistry::Constants::DiagnosticEventCode",

		CanonicalName: "DiagnosticEventCode",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::DiagnosticRegistry::DiagnosticEventDefinition",

		CanonicalName: "DiagnosticEventDefinition",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::DiagnosticRegistry::MessageFieldKind",

		CanonicalName: "MessageFieldKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::DiagnosticRegistry::MessageFieldDescriptor",

		CanonicalName: "MessageFieldDescriptor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::DiagnosticRegistry::MessageTelemetryProjection",

		CanonicalName: "MessageTelemetryProjection",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::DiagnosticRegistry::MessageLogProjection",

		CanonicalName: "MessageLogProjection",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::DiagnosticRegistry::MessageCatalogRow",

		CanonicalName: "MessageCatalogRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::DiagnosticRegistry::DiagnosticMessageDefinition",

		CanonicalName: "DiagnosticMessageDefinition",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::EffectLedger::EffectKind",

		CanonicalName: "EffectKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::EffectLedger::EffectDetail",

		CanonicalName: "EffectDetail",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::EffectLedger::EffectEntryBody",

		CanonicalName: "EffectEntryBody",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::EffectLedger::EffectEntryKind",

		CanonicalName: "EffectEntryKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::EffectLedger::EffectEntry",

		CanonicalName: "EffectEntry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::EffectLedger::EffectEntryWire",

		CanonicalName: "EffectEntryWire",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::EffectLedger::EffectCounter",

		CanonicalName: "EffectCounter",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::EffectLedger::EffectDuplicate",

		CanonicalName: "EffectDuplicate",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::EffectLedger::EffectLedgerViolation",

		CanonicalName: "EffectLedgerViolation",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::EffectLedger::EffectLedgerSnapshot",

		CanonicalName: "EffectLedgerSnapshot",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::EffectLedger::LedgerState",

		CanonicalName: "LedgerState",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::EmitCancel::CancelInvoke",

		CanonicalName: "CancelInvoke",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::ErrorTaxonomy::Constants::ErrorCode",

		CanonicalName: "ErrorCode",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::ErrorTaxonomy::ErrorCategory",

		CanonicalName: "ErrorCategory",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::ErrorTaxonomy::ErrorSeverity",

		CanonicalName: "ErrorSeverity",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::ErrorTaxonomy::ErrorDescriptor",

		CanonicalName: "ErrorDescriptor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::ErrorTaxonomy::ErrorWire",

		CanonicalName: "ErrorWire",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::ErrorTaxonomy::ErrorFieldKind",

		CanonicalName: "ErrorFieldKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::ErrorTaxonomy::ErrorCatalogFieldDescriptor",

		CanonicalName: "ErrorCatalogFieldDescriptor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::ErrorTaxonomy::ErrorCatalogRow",

		CanonicalName: "ErrorCatalogRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::Identity::RequestID",

		CanonicalName: "RequestID",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::Identity::SessionID",

		CanonicalName: "SessionID",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::Identity::RunID",

		CanonicalName: "RunID",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::Identity::CorrelationID",

		CanonicalName: "CorrelationID",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::Identity::UUID",

		CanonicalName: "UUID",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::Identity::Counter",

		CanonicalName: "Counter",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::ObjectOwnershipRegistry::ObjectOwnershipFamily",

		CanonicalName: "ObjectOwnershipFamily",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::ObjectOwnershipRegistry::ObjectOwnershipEntry",

		CanonicalName: "ObjectOwnershipEntry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::ObjectOwnershipRegistry::ObjectOwnershipReceipt",

		CanonicalName: "ObjectOwnershipReceipt",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::ObjectOwnershipRegistry::ObjectOwnershipRejection",

		CanonicalName: "ObjectOwnershipRejection",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::ObjectOwnershipRegistry::ObjectOwnershipOutcome",

		CanonicalName: "ObjectOwnershipOutcome",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::ObjectOwnershipRegistry::ObjectOwnershipCounters",

		CanonicalName: "ObjectOwnershipCounters",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::ObjectOwnershipRegistry::ObjectOwnershipDomAudit",

		CanonicalName: "ObjectOwnershipDomAudit",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::ObjectOwnershipRegistry::ObjectOwnershipRegistry",

		CanonicalName: "ObjectOwnershipRegistry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::Origin::Origin",

		CanonicalName: "Origin",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::Origin::OriginEnvelopeBody",

		CanonicalName: "OriginEnvelopeBody",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::Origin::OriginEnvelopeKind",

		CanonicalName: "OriginEnvelopeKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::Origin::OriginEnvelope",

		CanonicalName: "OriginEnvelope",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::Origin::OriginProvenance",

		CanonicalName: "OriginProvenance",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::Origin::ResolvedOriginBody",

		CanonicalName: "ResolvedOriginBody",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::Origin::ResolvedOriginKind",

		CanonicalName: "ResolvedOriginKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::Origin::ResolvedOrigin",

		CanonicalName: "ResolvedOrigin",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::RecordDiagnostic::DiagnosticEventCode",

		CanonicalName: "DiagnosticEventCode",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::RecordDiagnostic::DiagnosticSeverity",

		CanonicalName: "DiagnosticSeverity",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::RecordDiagnostic::DiagnosticFieldValue",

		CanonicalName: "DiagnosticFieldValue",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::RecordDiagnostic::DiagnosticFieldMap",

		CanonicalName: "DiagnosticFieldMap",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::RecordDiagnostic::DiagnosticCorrelation",

		CanonicalName: "DiagnosticCorrelation",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::RecordDiagnostic::DiagnosticRecordBody",

		CanonicalName: "DiagnosticRecordBody",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::RecordDiagnostic::DiagnosticRecordKind",

		CanonicalName: "DiagnosticRecordKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::RecordDiagnostic::DiagnosticRecord",

		CanonicalName: "DiagnosticRecord",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::RecordDiagnostic::DiagnosticSink",

		CanonicalName: "DiagnosticSink",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::RecordDiagnostic::DiagnosticSnapshotBody",

		CanonicalName: "DiagnosticSnapshotBody",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::RecordDiagnostic::DiagnosticSnapshotKind",

		CanonicalName: "DiagnosticSnapshotKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::RecordDiagnostic::DiagnosticSnapshot",

		CanonicalName: "DiagnosticSnapshot",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::RecordDiagnostic::DiagnosticJSONPayload",

		CanonicalName: "DiagnosticJSONPayload",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::ResolveLanguage::LanguageEnvironment",

		CanonicalName: "LanguageEnvironment",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Environment",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::Scope::Clock",

		CanonicalName: "Clock",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Scope",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::Scope::Timer",

		CanonicalName: "Timer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Scope",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::Scope::CancellationReason",

		CanonicalName: "CancellationReason",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Scope",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::Scope::CleanupGuard",

		CanonicalName: "CleanupGuard",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::Scope::CancellationSnapshotBody",

		CanonicalName: "CancellationSnapshotBody",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Scope",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::Scope::CancellationSnapshotKind",

		CanonicalName: "CancellationSnapshotKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::Scope::CancellationSnapshot",

		CanonicalName: "CancellationSnapshot",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::Scope::CancellationScope",

		CanonicalName: "CancellationScope",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Scope",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::Scope::NodeState",

		CanonicalName: "NodeState",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::Scope::CleanupSlot",

		CanonicalName: "CleanupSlot",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Slot",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::Scope::Node",

		CanonicalName: "Node",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Scope",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::SessionScope::FencedOutcome",

		CanonicalName: "FencedOutcome",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::SessionScope::SessionScope",

		CanonicalName: "SessionScope",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Scope",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::URIScheme::URISchemeRow",

		CanonicalName: "URISchemeRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::URIScheme::ResolvedURIScheme",

		CanonicalName: "ResolvedURIScheme",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Function::VSBufferLike::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Authentication::Codec",

		CanonicalName: "Codec",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Authentication::JSONValue",

		CanonicalName: "JSONValue",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Authentication::AuthenticationForceNewSessionOptions",

		CanonicalName: "AuthenticationForceNewSessionOptions",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Authentication::AuthenticationInteractiveOptions",

		CanonicalName: "AuthenticationInteractiveOptions",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Authentication::IRegisterAuthenticationProviderDetails",

		CanonicalName: "IRegisterAuthenticationProviderDetails",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Authentication::IMcpAuthenticationOptions",

		CanonicalName: "IMCPAuthenticationOptions",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Container_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Authentication::IAuthMetadataSource",

		CanonicalName: "IAuthMetadataSource",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Chat::Codec",

		CanonicalName: "Codec",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Chat::JSONValue",

		CanonicalName: "JSONValue",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Chat::IChatDebugEventCommonDto",

		CanonicalName: "IChatDebugEventCommonDTO",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Container_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Chat::IChatDebugMessageSectionDto",

		CanonicalName: "IChatDebugMessageSectionDTO",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Container_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Chat::ILanguageModelChatSelectorDto",

		CanonicalName: "ILanguageModelChatSelectorDTO",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Container_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Chat::IQuotaSnapshotDto",

		CanonicalName: "IQuotaSnapshotDTO",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Container_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Chat::IRateLimitSnapshotDto",

		CanonicalName: "IRateLimitSnapshotDTO",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Container_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Chat::IChatSessionDto",

		CanonicalName: "IChatSessionDTO",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Container_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Chat::IChatNewSessionRequestDto",

		CanonicalName: "IChatNewSessionRequestDTO",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Container_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Chat::ChatSessionContentContextDto",

		CanonicalName: "ChatSessionContentContextDTO",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Container_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::CodecRuntime::Codec",

		CanonicalName: "Codec",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::CodecRuntime::JSONValue",

		CanonicalName: "JSONValue",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::CodecRuntime::PrimitiveTag",

		CanonicalName: "PrimitiveTag",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::CodecRuntime::FieldMode",

		CanonicalName: "FieldMode",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::CodecRuntime::FieldCodec",

		CanonicalName: "FieldCodec",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::CodecRuntime::FieldType",

		CanonicalName: "FieldType",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::CodecRuntime::FieldRow",

		CanonicalName: "FieldRow",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Comments::Codec",

		CanonicalName: "Codec",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Comments::JSONValue",

		CanonicalName: "JSONValue",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Comments::CommentProviderFeatures",

		CanonicalName: "CommentProviderFeatures",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Comments::CommentChanges",

		CanonicalName: "CommentChanges",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Configuration::Codec",

		CanonicalName: "Codec",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Configuration::JSONValue",

		CanonicalName: "JSONValue",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Configuration::ITextEditorConfigurationUpdate",

		CanonicalName: "ITextEditorConfigurationUpdate",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Configuration::IResolvedTextEditorConfiguration",

		CanonicalName: "IResolvedTextEditorConfiguration",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Debug::Codec",

		CanonicalName: "Codec",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Debug::JSONValue",

		CanonicalName: "JSONValue",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Debug::IDebugConfiguration",

		CanonicalName: "IDebugConfiguration",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Debug::IStartDebuggingOptions",

		CanonicalName: "IStartDebuggingOptions",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Debug::IDebugSessionFullDto",

		CanonicalName: "IDebugSessionFullDTO",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Container_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Notebook::Codec",

		CanonicalName: "Codec",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Notebook::JSONValue",

		CanonicalName: "JSONValue",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Notebook::NotebookOutputItemDto",

		CanonicalName: "NotebookOutputItemDTO",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Container_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Notebook::NotebookOutputDto",

		CanonicalName: "NotebookOutputDTO",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Container_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Notebook::NotebookCellDataDto",

		CanonicalName: "NotebookCellDataDTO",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Container_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Notebook::NotebookDataDto",

		CanonicalName: "NotebookDataDTO",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Container_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Notebook::NotebookCellDto",

		CanonicalName: "NotebookCellDTO",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Container_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Output::Codec",

		CanonicalName: "Codec",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Output::OutputCreateDTO",

		CanonicalName: "OutputCreateDTO",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Output::OutputAppendDTO",

		CanonicalName: "OutputAppendDTO",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Output::OutputReplaceDTO",

		CanonicalName: "OutputReplaceDTO",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Output::OutputClearDTO",

		CanonicalName: "OutputClearDTO",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Output::OutputShowDTO",

		CanonicalName: "OutputShowDTO",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Output::OutputHideDTO",

		CanonicalName: "OutputHideDTO",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Output::OutputDisposeDTO",

		CanonicalName: "OutputDisposeDTO",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Shared::JSONValue",

		CanonicalName: "JSONValue",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Shared::Codec",

		CanonicalName: "Codec",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::SourceControl::Codec",

		CanonicalName: "Codec",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::SourceControl::JSONValue",

		CanonicalName: "JSONValue",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::SourceControl::SCMGroupFeatures",

		CanonicalName: "SCMGroupFeatures",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::SourceControl::SCMRawResource",

		CanonicalName: "SCMRawResource",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::SourceControl::SCMRawResourceSplice",

		CanonicalName: "SCMRawResourceSplice",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::SourceControl::SCMRawResourceSplices",

		CanonicalName: "SCMRawResourceSplices",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::SourceControl::SCMGroupRegistration",

		CanonicalName: "SCMGroupRegistration",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::StatusBar::Codec",

		CanonicalName: "Codec",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::StatusBar::JSONValue",

		CanonicalName: "JSONValue",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::StatusBar::AccessibilityInformation",

		CanonicalName: "AccessibilityInformation",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Information",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::StatusBar::StatusBarItemDTO",

		CanonicalName: "StatusBarItemDTO",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::StatusBar::StatusBarEntryPayload",

		CanonicalName: "StatusBarEntryPayload",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Storage::Codec",

		CanonicalName: "Codec",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Storage::JSONValue",

		CanonicalName: "JSONValue",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Storage::StorageEntryDTO",

		CanonicalName: "StorageEntryDTO",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Storage::StorageChangeEventDTO",

		CanonicalName: "StorageChangeEventDTO",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Task::Codec",

		CanonicalName: "Codec",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Task::JSONValue",

		CanonicalName: "JSONValue",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Task::ITaskPresentationOptionsDTO",

		CanonicalName: "ITaskPresentationOptionsDTO",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Task::ITaskSourceDTO",

		CanonicalName: "ITaskSourceDTO",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Task::ITaskExecutionDTO",

		CanonicalName: "ITaskExecutionDTO",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Task::ITaskProcessStartedDTO",

		CanonicalName: "ITaskProcessStartedDTO",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Task::ITaskProcessEndedDTO",

		CanonicalName: "ITaskProcessEndedDTO",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Task::ITaskFilterDTO",

		CanonicalName: "ITaskFilterDTO",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Task::ITaskSystemInfoDTO",

		CanonicalName: "ITaskSystemInfoDTO",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Telemetry::Codec",

		CanonicalName: "Codec",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Telemetry::TelemetryConfigurationDTO",

		CanonicalName: "TelemetryConfigurationDTO",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Terminal::Codec",

		CanonicalName: "Codec",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Terminal::JSONValue",

		CanonicalName: "JSONValue",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Terminal::TerminalLaunchConfig",

		CanonicalName: "TerminalLaunchConfiguration",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Container_FullWord",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Terminal::ITerminalDimensionsDto",

		CanonicalName: "ITerminalDimensionsDTO",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Container_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Terminal::ITerminalLinkDto",

		CanonicalName: "ITerminalLinkDTO",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Container_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Terminal::ITerminalQuickFixTerminalCommandDto",

		CanonicalName: "ITerminalQuickFixTerminalCommandDTO",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Container_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Terminal::ITerminalCommandDto",

		CanonicalName: "ITerminalCommandDTO",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Container_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Terminal::ITerminalCompletionContextDto",

		CanonicalName: "ITerminalCompletionContextDTO",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Container_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Testing::Codec",

		CanonicalName: "Codec",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Testing::JSONValue",

		CanonicalName: "JSONValue",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Testing::ITestRunProfile",

		CanonicalName: "ITestRunProfile",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Testing::ITestRunProfileReference",

		CanonicalName: "ITestRunProfileReference",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Testing::ITestControllerPatch",

		CanonicalName: "ITestControllerPatch",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Testing::ExtensionRunTestsRequest",

		CanonicalName: "ExtensionRunTestsRequest",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Message",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::TreeView::Codec",

		CanonicalName: "Codec",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::TreeView::JSONValue",

		CanonicalName: "JSONValue",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::TreeView::ITreeItemLabel",

		CanonicalName: "ITreeItemLabel",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::TreeView::ITreeItemCheckboxState",

		CanonicalName: "ITreeItemCheckboxState",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::TreeView::ITreeChildrenErrorDto",

		CanonicalName: "ITreeChildrenErrorDTO",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Container_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::TreeView::TreeViewOptionsDTO",

		CanonicalName: "TreeViewOptionsDTO",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Webview::Codec",

		CanonicalName: "Codec",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Webview::JSONValue",

		CanonicalName: "JSONValue",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Webview::WebviewInputDto",

		CanonicalName: "WebviewInputDTO",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Container_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Webview::WebviewPanelShowOptions",

		CanonicalName: "WebviewPanelShowOptions",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Webview::WebviewExtensionDescription",

		CanonicalName: "WebviewExtensionDescription",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Webview::IWebviewPortMapping",

		CanonicalName: "IWebviewPortMapping",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Webview::IWebviewContentOptions",

		CanonicalName: "IWebviewContentOptions",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Webview::IWebviewPanelOptions",

		CanonicalName: "IWebviewPanelOptions",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Webview::CustomEditorProviderCapabilities",

		CanonicalName: "CustomEditorProviderCapabilities",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Webview::CustomEditorDiffInitData",

		CanonicalName: "CustomEditorDiffInitData",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Webview::IWebviewInitData",

		CanonicalName: "IWebviewInitData",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Webview::WebviewContentOptionsDTO",

		CanonicalName: "WebviewContentOptionsDTO",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Workspace::Codec",

		CanonicalName: "Codec",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Workspace::JSONValue",

		CanonicalName: "JSONValue",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Workspace::IWorkspaceFolderLocationDto",

		CanonicalName: "IWorkspaceFolderLocationDTO",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Container_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Workspace::IWorkspaceFolderLocationsDto",

		CanonicalName: "IWorkspaceFolderLocationsDTO",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Container_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Workspace::IWorkspaceEditEntryMetadataDto",

		CanonicalName: "IWorkspaceEditEntryMetadataDTO",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Container_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::DecisionPolicy::DecisionPolicy::OperationClassDecision",

		CanonicalName: "OperationClassDecision",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::Endpoint::EndpointRow",

		CanonicalName: "EndpointRow",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::EnvironmentDescriptor::LandEnvironmentDescriptor",

		CanonicalName: "LandEnvironmentDescriptor",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::EnvironmentDescriptor::ProjectedEnvironmentDescriptor",

		CanonicalName: "ProjectedEnvironmentDescriptor",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::EnvironmentDescriptor::EnvironmentResource",

		CanonicalName: "EnvironmentResource",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::EnvironmentDescriptor::EnvironmentResourceURI",

		CanonicalName: "EnvironmentResourceURI",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::FeatureCore::Capability::CapabilityName",

		CanonicalName: "CapabilityName",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::FeatureCore::Runtime::FeatureName",

		CanonicalName: "FeatureName",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::FeatureCore::Runtime::ProfileKind",

		CanonicalName: "ProfileKind",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::FeatureCore::Runtime::ProfileBuild",

		CanonicalName: "ProfileBuild",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::FeatureCore::Runtime::ProfileRow",

		CanonicalName: "ProfileRow",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::FeatureCore::ServicePlan::ServiceHost",

		CanonicalName: "ServiceHost",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::FeatureCore::ServicePlan::ServicePlanRow",

		CanonicalName: "ServicePlanRow",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::ObjectOwnership::ObjectOwnershipFamily",

		CanonicalName: "ObjectOwnershipFamily",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::ObjectOwnership::ObjectOwnershipIDShape",

		CanonicalName: "ObjectOwnershipIDShape",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::ObjectOwnership::ObjectOwnershipRegistration",

		CanonicalName: "ObjectOwnershipRegistration",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::ObjectOwnership::ObjectOwnershipDisposal",

		CanonicalName: "ObjectOwnershipDisposal",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::ObjectOwnership::ObjectOwnershipOwnerRole",

		CanonicalName: "ObjectOwnershipOwnerRole",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::ObjectOwnership::ObjectOwnershipRuntimeRegistry",

		CanonicalName: "ObjectOwnershipRuntimeRegistry",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::ObjectOwnership::ObjectOwnershipRow",

		CanonicalName: "ObjectOwnershipRow",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::ObjectOwnership::ObjectOwnershipDomAudit",

		CanonicalName: "ObjectOwnershipDomAudit",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::PathLayout::PathLayoutEntry",

		CanonicalName: "PathLayoutEntry",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::ProviderRegistration::ProviderRegistration::ObjectOwnershipEntry",

		CanonicalName: "ObjectOwnershipEntry",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::ProviderRegistration::ProviderRegistration::ObjectOwnershipRejection",

		CanonicalName: "ObjectOwnershipRejection",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::ProviderRegistration::ProviderRegistration::ProviderRegistrationFamily",

		CanonicalName: "ProviderRegistrationFamily",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::ProviderRegistration::ProviderRegistration::ProviderRegistrationKeyKind",

		CanonicalName: "ProviderRegistrationKeyKind",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::ProviderRegistration::ProviderRegistration::ProviderRegistrationRow",

		CanonicalName: "ProviderRegistrationRow",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::ProviderRegistration::ProviderRegistration::ProviderRegistrationRefusalCode",

		CanonicalName: "ProviderRegistrationRefusalCode",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::ProviderRegistration::ProviderRegistration::ProviderRegistrationRefusal",

		CanonicalName: "ProviderRegistrationRefusal",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::ProviderRegistration::ProviderRegistration::ProviderRegistrationEntry",

		CanonicalName: "ProviderRegistrationEntry",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::ProviderRegistration::ProviderRegistration::ProviderRegistrationOutcome",

		CanonicalName: "ProviderRegistrationOutcome",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::ProviderRegistration::ProviderRegistration::ProviderRegistrationResult",

		CanonicalName: "ProviderRegistrationResult",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::ProviderRegistration::ProviderRegistration::ProviderRegistrationBroker",

		CanonicalName: "ProviderRegistrationBroker",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::StateAuthority::StateAuthority::StateAuthorityMatrixShape",

		CanonicalName: "StateAuthorityMatrixShape",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::TelemetrySchema::Constants::TelemetryEventName",

		CanonicalName: "TelemetryEventName",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::TelemetrySchema::TelemetryPropertyDefinition",

		CanonicalName: "TelemetryPropertyDefinition",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::TelemetrySchema::TelemetryEventDefinition",

		CanonicalName: "TelemetryEventDefinition",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::TelemetrySchema::TelemetryMapping",

		CanonicalName: "TelemetryMapping",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Relation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::TelemetrySchema::TelemetryValidation",

		CanonicalName: "TelemetryValidation",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::TerminalRegistry::TerminalPlatform",

		CanonicalName: "TerminalPlatform",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::TerminalRegistry::TerminalShellFamily",

		CanonicalName: "TerminalShellFamily",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::TerminalRegistry::TerminalShellLandType",

		CanonicalName: "TerminalShellLandType",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::TerminalRegistry::TerminalInjectionKind",

		CanonicalName: "TerminalInjectionKind",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::TerminalRegistry::TerminalIntegration",

		CanonicalName: "TerminalIntegration",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::TerminalRegistry::TerminalShellRow",

		CanonicalName: "TerminalShellRow",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::TerminalRegistry::TerminalProfileSource",

		CanonicalName: "TerminalProfileSource",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::TerminalRegistry::TerminalProfileRow",

		CanonicalName: "TerminalProfileRow",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::TerminalRegistry::TerminalDefaultStepKind",

		CanonicalName: "TerminalDefaultStepKind",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::TerminalRegistry::TerminalDefaultStepRow",

		CanonicalName: "TerminalDefaultStepRow",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::TerminalRegistry::TerminalEnvironmentKind",

		CanonicalName: "TerminalEnvironmentKind",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::TerminalRegistry::TerminalEnvironmentLayer",

		CanonicalName: "TerminalEnvironmentLayer",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::TerminalRegistry::TerminalEnvironmentRow",

		CanonicalName: "TerminalEnvironmentRow",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::TerminalRegistry::TerminalOSCProtocol",

		CanonicalName: "TerminalOSCProtocol",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::TerminalRegistry::TerminalOSCAction",

		CanonicalName: "TerminalOSCAction",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::TerminalRegistry::TerminalOSCNonce",

		CanonicalName: "TerminalOSCNonce",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::TerminalRegistry::TerminalOSCRow",

		CanonicalName: "TerminalOSCRow",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::TerminalRegistry::TerminalPTYStatus",

		CanonicalName: "TerminalPTYStatus",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::TerminalRegistry::TerminalPTYBackendRow",

		CanonicalName: "TerminalPTYBackendRow",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::TerminalRegistry::TerminalPersistenceKind",

		CanonicalName: "TerminalPersistenceKind",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::TerminalRegistry::TerminalPersistenceValueType",

		CanonicalName: "TerminalPersistenceValueType",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::TerminalRegistry::TerminalPersistenceRow",

		CanonicalName: "TerminalPersistenceRow",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::TerminalRegistry::TerminalOperatingPlatform",

		CanonicalName: "TerminalOperatingPlatform",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::TransportPolicy::Policy::TransportCarrier",

		CanonicalName: "TransportCarrier",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::TransportPolicy::Policy::Framing",

		CanonicalName: "Framing",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::TransportPolicy::Policy::EnvelopeKind",

		CanonicalName: "EnvelopeKind",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::TransportPolicy::Policy::Correlation",

		CanonicalName: "Correlation",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::TransportPolicy::Policy::Cancellation",

		CanonicalName: "Cancellation",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::TransportPolicy::Policy::ErrorShape",

		CanonicalName: "ErrorShape",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::TransportPolicy::Policy::Backpressure",

		CanonicalName: "Backpressure",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::TransportPolicy::Policy::Coalescing",

		CanonicalName: "Coalescing",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::TransportPolicy::Policy::FieldRole",

		CanonicalName: "FieldRole",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::TransportPolicy::Policy::TransportCarrierPolicy",

		CanonicalName: "TransportCarrierPolicy",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::TransportPolicy::Policy::EnvelopeField",

		CanonicalName: "EnvelopeField",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Field",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::TransportPolicy::Policy::CoalescingPolicy",

		CanonicalName: "CoalescingPolicy",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::TransportPolicy::ChannelPolicy",

		CanonicalName: "ChannelPolicy",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::URISchemeRegistry::URISchemeFamily",

		CanonicalName: "URISchemeFamily",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::URISchemeRegistry::URISchemeMatch",

		CanonicalName: "URISchemeMatch",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::URISchemeRegistry::URISchemeAuthority",

		CanonicalName: "URISchemeAuthority",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::URISchemeRegistry::URISchemePath",

		CanonicalName: "URISchemePath",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::URISchemeRegistry::URISchemeCapability",

		CanonicalName: "URISchemeCapability",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::URISchemeRegistry::URISchemeOrigin",

		CanonicalName: "URISchemeOrigin",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::URISchemeRegistry::URISchemeNavigation",

		CanonicalName: "URISchemeNavigation",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Generated::URISchemeRegistry::URISchemeRow",

		CanonicalName: "URISchemeRow",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Access.d::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Access::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Data.d::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Data::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Decrypt.d::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Decrypt::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Encrypt.d::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Encrypt::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Get.d::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Get::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Object.d::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Object::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Put.d::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Put::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Redirect.d::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Redirect::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Response.d::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Response::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Uint8ArrayFromObject.d::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Uint8ArrayFromObject::Interface",

		CanonicalName: "Interface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Contract::Manifest::Entry::EntryRow",

		CanonicalName: "EntryRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Contract::Manifest::Entry::Entry",

		CanonicalName: "Entry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Contract::Manifest::Entry::EntryNotice",

		CanonicalName: "EntryNotice",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Contract::Manifest::Entry::ChannelRow",

		CanonicalName: "ChannelRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Contract::Manifest::Entry::Channel",

		CanonicalName: "Channel",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Communication::Transport::Contract::Manifest::Entry::ChannelNotice",

		CanonicalName: "ChannelNotice",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Contract::Configuration::DTO::Target::Enum",

		CanonicalName: "Enum",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Domain::Route::Overlays::Overlay",

		CanonicalName: "Overlay",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Domain::RouteShell::Table::Shell",

		CanonicalName: "Shell",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
];
