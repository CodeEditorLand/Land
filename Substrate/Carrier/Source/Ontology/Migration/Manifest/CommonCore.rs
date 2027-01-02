//! # Carrier::Ontology::Migration::Manifest::CommonCore: Element/Common (core Notice/Surface/Ontology + TS Container/Ontology projections) declaration shard
//!
//! ## Contract
//!
//! - Static authored migration rows for first-party type declarations owned by
//!   Element/Common (core Notice/Surface/Ontology + TS Container/Ontology
//!   projections).
//! - Rows are typed `CuratedEntry` values referencing classification groups
//!   in `Classification::GROUPS`.
//!
//! ## Limits
//!
//! - Data only; registry/validation live in Registry/Validation.
use super::super::CuratedEntry;
use super::super::Entry::{FieldChange, FieldTransitionRow};

pub static CURATED: &[CuratedEntry::Struct] = &[
	CuratedEntry::Struct {
		ID: "Common::Notice::EffectKind",

		CanonicalName: "EffectKind",

		NewPath: None,

		Classification: "CoreNoticeKind",

		Dependencies: &["Kind", "Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::NoticeSupport::NoticeAuthorityKind::Enum",

		CanonicalName: "Enum",

		NewPath: None,

		Classification: "Reviewed_MacroGenerated_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::NoticeSupport::NoticeAbilityKind::Enum",

		CanonicalName: "Enum",

		NewPath: None,

		Classification: "Reviewed_MacroGenerated_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::NoticeSupport::NoticeViewKind::Enum",

		CanonicalName: "Enum",

		NewPath: None,

		Classification: "Reviewed_MacroGenerated_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::NoticeSupport::NoticeStoreKind::Enum",

		CanonicalName: "Enum",

		NewPath: None,

		Classification: "Reviewed_MacroGenerated_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::NoticeSupport::NoticeLayoutKind::Enum",

		CanonicalName: "Enum",

		NewPath: None,

		Classification: "Reviewed_MacroGenerated_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::NoticeSupport::NoticeWireKind::Enum",

		CanonicalName: "Enum",

		NewPath: None,

		Classification: "Reviewed_MacroGenerated_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::NoticeSupport::Fact",

		CanonicalName: "Fact",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::NoticeSupport::Upstream",

		CanonicalName: "Upstream",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::NoticeSupport::NoticeSet",

		CanonicalName: "NoticeSet",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::NoticeSupport::NoticeList",

		CanonicalName: "NoticeList",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::NoticeSupport::NoticePipeline",

		CanonicalName: "NoticePipeline",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::NoticeSupport::NoticeAny",

		CanonicalName: "NoticeAny",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::NoticeSupport::NoticeEither",

		CanonicalName: "NoticeEither",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::NoticeSupport::NoticeTuple",

		CanonicalName: "NoticeTuple",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::NoticeSupport::NoticeVisitor",

		CanonicalName: "NoticeVisitor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::NoticeSupport::NoticeGate",

		CanonicalName: "NoticeGate",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::NoticeSupport::NoticeValidator",

		CanonicalName: "NoticeValidator",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::NoticeSupport::NoticeProjection",

		CanonicalName: "NoticeProjection",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::NoticeSupport::NoticeCompositionView",

		CanonicalName: "NoticeCompositionView",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::NoticeSupport::NoticeChannelGate",

		CanonicalName: "NoticeChannelGate",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::NoticeSupport::NoticeChannelValidator",

		CanonicalName: "NoticeChannelValidator",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::NoticeSupport::Test::SampleKind",

		CanonicalName: "SampleKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Channel::ChannelDirection::Enum",

		CanonicalName: "Enum",

		NewPath: None,

		Classification: "Reviewed_MacroGenerated_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Channel::ChannelScope::Enum",

		CanonicalName: "Enum",

		NewPath: None,

		Classification: "Reviewed_MacroGenerated_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Channel::ChannelRetention::Enum",

		CanonicalName: "Enum",

		NewPath: None,

		Classification: "Reviewed_MacroGenerated_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Channel::ChannelBackpressure::Enum",

		CanonicalName: "Enum",

		NewPath: None,

		Classification: "Reviewed_MacroGenerated_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Channel::ChannelAck::Enum",

		CanonicalName: "Enum",

		NewPath: None,

		Classification: "Reviewed_MacroGenerated_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Channel::ChannelDispatch::Enum",

		CanonicalName: "Enum",

		NewPath: None,

		Classification: "Reviewed_MacroGenerated_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Channel::ChannelPolicy::Enum",

		CanonicalName: "Enum",

		NewPath: None,

		Classification: "Reviewed_MacroGenerated_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Channel::ChannelFilter::Enum",

		CanonicalName: "Enum",

		NewPath: None,

		Classification: "Reviewed_MacroGenerated_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Channel::ChannelSubscriber::Enum",

		CanonicalName: "Enum",

		NewPath: None,

		Classification: "Reviewed_MacroGenerated_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Channel::ChannelCodec::Enum",

		CanonicalName: "Enum",

		NewPath: None,

		Classification: "Reviewed_MacroGenerated_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Channel::ChannelTable::Enum",

		CanonicalName: "Enum",

		NewPath: None,

		Classification: "Reviewed_MacroGenerated_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Descriptor::Struct",

		CanonicalName: "SurfaceDescriptorRow",

		NewPath: None,

		Classification: "CoreSurfaceDescriptorRow",

		Dependencies: &["SurfaceDescriptor", "Notice"],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "Descriptor::Struct",

			OldType: "SurfaceDescriptorRow (Descriptor::Struct)",

			NewName: "SurfaceDescriptorRow",

			NewType: "Row<SurfaceKind> body row",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "SurfaceDescriptor = Notice<SurfaceKind>; Descriptor::Struct stays the typed body row alias SurfaceDescriptorRow.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Descriptor::Seed",

		CanonicalName: "DescriptorSeed",

		NewPath: None,

		Classification: "CoreDescriptorSeed",

		Dependencies: &["SurfaceDescriptorRow"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Effect::Row",

		CanonicalName: "EffectRow",

		NewPath: None,

		Classification: "CoreSurfaceRow",

		Dependencies: &["EffectKind", "Notice"],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "Effect::Row",

			OldType: "Effect::Row",

			NewName: "EffectRow",

			NewType: "EffectRow",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Canonical alias: the old type name resolves to the canonical owner type.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Effect::EffectRow",

		CanonicalName: "EffectRow",

		NewPath: None,

		Classification: "CoreSurfaceRow",

		Dependencies: &["EffectKind", "Notice"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Facet::FacetsCollection",

		CanonicalName: "Facets",

		NewPath: None,

		Classification: "CoreFacetsAlias",

		Dependencies: &["Facets"],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "FacetsCollection",

			OldType: "FacetsCollection",

			NewName: "Facets",

			NewType: "Facets",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Canonical alias: the old type name resolves to the canonical owner type.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Gap::Graph::Struct",

		CanonicalName: "GapGraphRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Graph_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Gap::Graph::Counts",

		CanonicalName: "GapGraphCounts",

		NewPath: None,

		Classification: "CoreGapGraphCounts",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Gap::GapKind",

		CanonicalName: "GapKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Gap::Step",

		CanonicalName: "Step",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Gap::Row",

		CanonicalName: "GapRow",

		NewPath: None,

		Classification: "CoreSurfaceRow",

		Dependencies: &["Gap", "GapKind"],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "Gap::Row",

			OldType: "Gap::Row",

			NewName: "GapRow",

			NewType: "GapRow",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Canonical alias: the old type name resolves to the canonical owner type.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Gap::Gap",

		CanonicalName: "Gap",

		NewPath: None,

		Classification: "CoreSurfaceAlias",

		Dependencies: &["Notice", "GapKind"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Inventory::Row",

		CanonicalName: "Row",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Inventory::InventoryKind",

		CanonicalName: "InventoryKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Inventory::InventoryRow",

		CanonicalName: "InventoryRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Inventory::SurfaceDescriptorBody",

		CanonicalName: "SurfaceDescriptorBody",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Kind::Enum",

		CanonicalName: "SurfaceKind",

		NewPath: None,

		Classification: "CoreSurfaceKind",

		Dependencies: &["Notice", "SurfaceDescriptorRow"],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "Kind::Enum",

			OldType: "Kind::Enum",

			NewName: "SurfaceKind",

			NewType: "SurfaceKind",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Canonical alias: the old type name resolves to the canonical owner type.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Knowledge::Row",

		CanonicalName: "KnowledgeRow",

		NewPath: None,

		Classification: "CoreSurfaceRow",

		Dependencies: &["KnowledgeKind", "Notice"],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "Knowledge::Row",

			OldType: "Knowledge::Row",

			NewName: "KnowledgeRow",

			NewType: "KnowledgeRow",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Canonical alias: the old type name resolves to the canonical owner type.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Knowledge::KnowledgeRow",

		CanonicalName: "KnowledgeRow",

		NewPath: None,

		Classification: "CoreSurfaceRow",

		Dependencies: &["KnowledgeKind", "Notice"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Mapping::Owner::Enum",

		CanonicalName: "Enum",

		NewPath: None,

		Classification: "Reviewed_MacroGenerated_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Mapping::ReplyPolicy::Enum",

		CanonicalName: "Enum",

		NewPath: None,

		Classification: "Reviewed_MacroGenerated_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Mapping::EffectPolicy::Enum",

		CanonicalName: "Enum",

		NewPath: None,

		Classification: "Reviewed_MacroGenerated_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Mapping::Guard::Enum",

		CanonicalName: "Enum",

		NewPath: None,

		Classification: "Reviewed_MacroGenerated_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Mapping::SessionScope::Enum",

		CanonicalName: "Enum",

		NewPath: None,

		Classification: "Reviewed_MacroGenerated_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Mapping::Direction::Enum",

		CanonicalName: "Enum",

		NewPath: None,

		Classification: "Reviewed_MacroGenerated_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Mapping::Tier::Enum",

		CanonicalName: "Enum",

		NewPath: None,

		Classification: "Reviewed_MacroGenerated_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Mapping::SurfaceRow",

		CanonicalName: "SurfaceRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Relation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Measurement::Struct",

		CanonicalName: "SurfaceMeasurement",

		NewPath: None,

		Classification: "CoreSurfaceMeasurement",

		Dependencies: &["SurfaceDescriptorRow"],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "Measurement::Struct",

			OldType: "Measurement::Struct",

			NewName: "SurfaceMeasurement",

			NewType: "SurfaceMeasurement",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Canonical alias: the old type name resolves to the canonical owner type.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Pattern::Enum",

		CanonicalName: "SurfacePatternKind",

		NewPath: None,

		Classification: "CoreSurfacePatternKind",

		Dependencies: &["SurfacePattern"],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "Pattern::Enum",

			OldType: "Pattern::Enum",

			NewName: "SurfacePatternKind",

			NewType: "SurfacePatternKind",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Canonical alias: the old type name resolves to the canonical owner type.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Pattern::SurfacePattern",

		CanonicalName: "SurfacePattern",

		NewPath: None,

		Classification: "CoreSurfaceTrait",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Pattern::CommunicationPattern",

		CanonicalName: "CommunicationPattern",

		NewPath: None,

		Classification: "CoreSurfaceTrait",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Pattern::RequestResponse",

		CanonicalName: "RequestResponse",

		NewPath: None,

		Classification: "CoreSurfacePatternMarker",

		Dependencies: &["SurfacePattern"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Pattern::Notification",

		CanonicalName: "Notification",

		NewPath: None,

		Classification: "CoreSurfacePatternMarker",

		Dependencies: &["SurfacePattern"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Pattern::Event",

		CanonicalName: "Event",

		NewPath: None,

		Classification: "CoreSurfacePatternMarker",

		Dependencies: &["SurfacePattern"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Pattern::Stream",

		CanonicalName: "Stream",

		NewPath: None,

		Classification: "CoreSurfacePatternMarker",

		Dependencies: &["SurfacePattern"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Pattern::ProviderRegistration",

		CanonicalName: "ProviderRegistration",

		NewPath: None,

		Classification: "CoreSurfacePatternMarker",

		Dependencies: &["SurfacePattern"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Pattern::ObjectHandle",

		CanonicalName: "ObjectHandle",

		NewPath: None,

		Classification: "CoreSurfacePatternMarker",

		Dependencies: &["SurfacePattern"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Pattern::StateSnapshot",

		CanonicalName: "StateSnapshot",

		NewPath: None,

		Classification: "CoreSurfacePatternMarker",

		Dependencies: &["SurfacePattern"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Pattern::Effect",

		CanonicalName: "Effect",

		NewPath: None,

		Classification: "CoreSurfacePatternMarker",

		Dependencies: &["SurfacePattern"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Pattern::Callback",

		CanonicalName: "Callback",

		NewPath: None,

		Classification: "CoreSurfacePatternMarker",

		Dependencies: &["SurfacePattern"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Pattern::Command",

		CanonicalName: "Command",

		NewPath: None,

		Classification: "CoreSurfacePatternMarker",

		Dependencies: &["SurfacePattern"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Pattern::WebviewMessage",

		CanonicalName: "WebviewMessage",

		NewPath: None,

		Classification: "CoreSurfacePatternMarker",

		Dependencies: &["SurfacePattern"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Pattern::ExternalProtocol",

		CanonicalName: "ExternalProtocol",

		NewPath: None,

		Classification: "CoreSurfacePatternMarker",

		Dependencies: &["SurfacePattern"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Pattern::Derivation",

		CanonicalName: "Derivation",

		NewPath: None,

		Classification: "CoreSurfacePatternMarker",

		Dependencies: &["SurfacePattern"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Pattern::LocalOnly",

		CanonicalName: "LocalOnly",

		NewPath: None,

		Classification: "CoreSurfacePatternMarker",

		Dependencies: &["SurfacePattern"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Process::Row",

		CanonicalName: "ProcessRow",

		NewPath: None,

		Classification: "CoreSurfaceRow",

		Dependencies: &["ProcessKind", "Notice"],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "Process::Row",

			OldType: "Process::Row",

			NewName: "ProcessRow",

			NewType: "ProcessRow",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Canonical alias: the old type name resolves to the canonical owner type.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Process::ProcessRow",

		CanonicalName: "ProcessRow",

		NewPath: None,

		Classification: "CoreSurfaceRow",

		Dependencies: &["ProcessKind", "Notice"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Process::Coverage",

		CanonicalName: "Coverage",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Process::Edges",

		CanonicalName: "Edges",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Process::Stage",

		CanonicalName: "Stage",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Process::Pipeline",

		CanonicalName: "Pipeline",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Composite",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Project::Selector",

		CanonicalName: "Selector",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Report::Struct",

		CanonicalName: "SurfaceReportRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Runtime::Codec",

		CanonicalName: "Codec",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Runtime::JsonCodec",

		CanonicalName: "JSONCodec",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Runtime::OwnerGate",

		CanonicalName: "OwnerGate",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Runtime::FixedOwnerGate",

		CanonicalName: "FixedOwnerGate",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Runtime::Router",

		CanonicalName: "Router",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Runtime::DescriptorRouter",

		CanonicalName: "DescriptorRouter",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Runtime::EffectLedger",

		CanonicalName: "EffectLedger",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Runtime::MemoryEffectLedger",

		CanonicalName: "MemoryEffectLedger",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Runtime::Gate",

		CanonicalName: "Gate",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Runtime::DescriptorGate",

		CanonicalName: "DescriptorGate",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Runtime::Diagnostics",

		CanonicalName: "Diagnostics",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Runtime::Surface",

		CanonicalName: "Surface",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Runtime::Bridge",

		CanonicalName: "Bridge",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::State::Implementation::Enum",

		CanonicalName: "Enum",

		NewPath: None,

		Classification: "Reviewed_MacroGenerated_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::State::Verification::Enum",

		CanonicalName: "Enum",

		NewPath: None,

		Classification: "Reviewed_MacroGenerated_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::TypeShape::Description::ShapeDescriptionKind::Enum",

		CanonicalName: "Enum",

		NewPath: None,

		Classification: "Reviewed_MacroGenerated_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::TypeShape::Description::TypeRef",

		CanonicalName: "TypeRef",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Relation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::TypeShape::Description::ShapeDescriptionMember",

		CanonicalName: "ShapeDescriptionMember",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Field",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::TypeShape::Description::ShapeDescription",

		CanonicalName: "ShapeDescription",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::TypeShape::Description::CoreType::Enum",

		CanonicalName: "Enum",

		NewPath: None,

		Classification: "Reviewed_MacroGenerated_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::TypeShape::Description::Visitor",

		CanonicalName: "Visitor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::TypeShape::Description::DescriptionCatalog",

		CanonicalName: "DescriptionCatalog",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::TypeShape::Fact::ShapeCategory::Enum",

		CanonicalName: "Enum",

		NewPath: None,

		Classification: "Reviewed_MacroGenerated_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::TypeShape::Fact::DeclarationFact",

		CanonicalName: "DeclarationFact",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::TypeShape::Fact::ProtocolMethodFact",

		CanonicalName: "ProtocolMethodFact",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::TypeShape::Fact::ProtocolShapeFact",

		CanonicalName: "ProtocolShapeFact",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::TypeShape::Fact::CommandFact",

		CanonicalName: "CommandFact",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::TypeShape::Fact::ContextKeyFact",

		CanonicalName: "ContextKeyFact",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::TypeShape::Fact::ProviderFact",

		CanonicalName: "ProviderFact",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::TypeShape::Fact::ObjectFact",

		CanonicalName: "ObjectFact",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::TypeShape::Fact::ContributionFact",

		CanonicalName: "ContributionFact",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::TypeShape::Fact::WireFact",

		CanonicalName: "WireFact",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::TypeShape::Fact::EventFact",

		CanonicalName: "EventFact",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::TypeShape::Fact::StateFact",

		CanonicalName: "StateFact",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::TypeShape::Fact::EffectFact",

		CanonicalName: "EffectFact",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::TypeShape::Fact::HandleFact",

		CanonicalName: "HandleFact",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::TypeShape::Fact::DerivationFact",

		CanonicalName: "DerivationFact",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::TypeShape::Fact::BuildProfileShapeFact",

		CanonicalName: "BuildProfileShapeFact",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::TypeShape::Fact::VersionShapeFact",

		CanonicalName: "VersionShapeFact",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::TypeShape::Fact::ShapeFact",

		CanonicalName: "ShapeFact",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::TypeShape::Fact::ShapeMapping",

		CanonicalName: "ShapeMapping",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Relation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::TypeShape::Fact::ShapeFactCatalog",

		CanonicalName: "ShapeFactCatalog",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::TypeShape::Fact::ShapeDiff",

		CanonicalName: "ShapeDiff",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::TypeShape::Fact::CompatibilityOverlay",

		CanonicalName: "CompatibilityOverlay",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::TypeShape::TypeKind::Enum",

		CanonicalName: "Enum",

		NewPath: None,

		Classification: "Reviewed_MacroGenerated_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::TypeShape::DeclarationKind::Enum",

		CanonicalName: "Enum",

		NewPath: None,

		Classification: "Reviewed_MacroGenerated_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::TypeShape::MemberKind::Enum",

		CanonicalName: "Enum",

		NewPath: None,

		Classification: "Reviewed_MacroGenerated_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::TypeShape::Optionality::Enum",

		CanonicalName: "Enum",

		NewPath: None,

		Classification: "Reviewed_MacroGenerated_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::TypeShape::TypeRef",

		CanonicalName: "TypeRef",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Relation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::TypeShape::TypeMember",

		CanonicalName: "TypeMember",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Field",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::TypeShape::TypeParameter",

		CanonicalName: "TypeParameter",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Field",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::TypeShape::TypeArgument",

		CanonicalName: "TypeArgument",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Field",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::TypeShape::UnionCase",

		CanonicalName: "UnionCase",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::TypeShape::Overload",

		CanonicalName: "Overload",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::TypeShape::EventType",

		CanonicalName: "EventType",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::TypeShape::ThenableType",

		CanonicalName: "ThenableType",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::TypeShape::URIType",

		CanonicalName: "URIType",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::TypeShape::BytesType",

		CanonicalName: "BytesType",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::TypeShape::DisposableType",

		CanonicalName: "DisposableType",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::TypeShape::CancellationTokenType",

		CanonicalName: "CancellationTokenType",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::TypeShape::Namespace",

		CanonicalName: "Namespace",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Namespace",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::TypeShape::GenericBinding",

		CanonicalName: "GenericBinding",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Link",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::TypeShape::TypeSignature",

		CanonicalName: "TypeSignature",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::TypeShape::Sample",

		CanonicalName: "Sample",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::TypeShape::Parse::Struct",

		CanonicalName: "TypeShapeRow",

		NewPath: None,

		Classification: "CoreTypeShapeRow",

		Dependencies: &["TypeShape", "Notice"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::TypeShape::Parse::Row",

		CanonicalName: "TypeShapeRow",

		NewPath: None,

		Classification: "CoreTypeShapeRow",

		Dependencies: &["TypeShape", "Notice"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::TypeShape::Parse::TypeShape",

		CanonicalName: "TypeShape",

		NewPath: None,

		Classification: "CoreTypeShapeAlias",

		Dependencies: &["Notice", "TypeShapeKind"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::TypeShape::Parse::TypeShapeKindOf",

		CanonicalName: "TypeShapeKindOf",

		NewPath: None,

		Classification: "CoreSurfaceTrait",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Atom::AtomValue",

		CanonicalName: "AtomValue",

		NewPath: None,

		Classification: "TypeScriptProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Atom::Atom",

		CanonicalName: "Atom",

		NewPath: None,

		Classification: "TypeScriptProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Atom::AtomKind",

		CanonicalName: "AtomKind",

		NewPath: None,

		Classification: "TypeScriptProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Carrier::Sort",

		CanonicalName: "Sort",

		NewPath: None,

		Classification: "TypeScriptProjection_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Carrier::EntitySort",

		CanonicalName: "EntitySort",

		NewPath: None,

		Classification: "TypeScriptProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Carrier::UniverseSort",

		CanonicalName: "UniverseSort",

		NewPath: None,

		Classification: "TypeScriptProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Carrier::UniverseBody",

		CanonicalName: "UniverseFields",

		NewPath: None,

		Classification: "Mapped_RenamePropagate_Container_ModuleQualified",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Carrier::UniverseKind",

		CanonicalName: "UniverseKind",

		NewPath: None,

		Classification: "TypeScriptProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Carrier::Universe",

		CanonicalName: "Universe",

		NewPath: None,

		Classification: "TypeScriptProjection_Universal",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Carrier::CarrierMap",

		CanonicalName: "CarrierMap",

		NewPath: None,

		Classification: "TypeScriptProjection_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Carrier::Carrier",

		CanonicalName: "Carrier",

		NewPath: None,

		Classification: "TypeScriptProjection_Universal",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Carrier::Term",

		CanonicalName: "Term",

		NewPath: None,

		Classification: "TypeScriptProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Channel::ChannelKind",

		CanonicalName: "ChannelKind",

		NewPath: None,

		Classification: "TypeScriptProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Channel::Channel",

		CanonicalName: "Channel",

		NewPath: None,

		Classification: "TypeScriptProjection_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Channel::NoticeChannel",

		CanonicalName: "Channel",

		NewPath: None,

		Classification: "Mapped_RenamePropagate_Channel_ModuleQualified",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Channel::NoticeChannelRoute",

		CanonicalName: "NoticeChannelRoute",

		NewPath: None,

		Classification: "TypeScriptProjection_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Channel::NoticeChannelDelivery",

		CanonicalName: "NoticeChannelDelivery",

		NewPath: None,

		Classification: "TypeScriptProjection_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Channel::ChannelSubject",

		CanonicalName: "ChannelSubject",

		NewPath: None,

		Classification: "TypeScriptProjection_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Channel::ChannelNotice",

		CanonicalName: "ChannelNotice",

		NewPath: None,

		Classification: "TypeScriptProjection_Notice",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Container::Container",

		CanonicalName: "Container",

		NewPath: None,

		Classification: "TypeScriptProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Container::Notice",

		CanonicalName: "Container",

		NewPath: None,

		Classification: "CoreNoticeAlias",

		Dependencies: &[],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "Notice",

			OldType: "Notice",

			NewName: "Container",

			NewType: "Container",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Canonical alias: the old type name resolves to the canonical owner type.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Container::Row",

		CanonicalName: "Container",

		NewPath: None,

		Classification: "CoreContainerAlias",

		Dependencies: &[],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "Row",

			OldType: "Row",

			NewName: "Container",

			NewType: "Container",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Canonical alias: the old type name resolves to the canonical owner type.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Container::ContainerReference",

		CanonicalName: "ContainerRef",

		NewPath: None,

		Classification: "Mapped_RenamePropagate_Relation_ModuleQualified",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Container::ContainerBody",

		CanonicalName: "ContainerFields",

		NewPath: None,

		Classification: "Mapped_RenamePropagate_Container_ModuleQualified",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Container::ContainerKind",

		CanonicalName: "ContainerKind",

		NewPath: None,

		Classification: "TypeScriptProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Container::Nest",

		CanonicalName: "Nest",

		NewPath: None,

		Classification: "TypeScriptProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Container::ContainerId",

		CanonicalName: "ContainerID",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Semantic_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Container::ContainerRowMeasure",

		CanonicalName: "ContainerRowMeasure",

		NewPath: None,

		Classification: "TypeScriptProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Container::ContainerRowStatus",

		CanonicalName: "ContainerRowStatus",

		NewPath: None,

		Classification: "TypeScriptProjection_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Entity::Entity",

		CanonicalName: "Entity",

		NewPath: None,

		Classification: "TypeScriptProjection_Entity",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Entity::UniversalEntity",

		CanonicalName: "UniversalEntity",

		NewPath: None,

		Classification: "TypeScriptProjection_Entity",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Facet::NoticeFacet",

		CanonicalName: "NoticeFacet",

		NewPath: None,

		Classification: "TypeScriptProjection_Facet",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Facet::FacetRow",

		CanonicalName: "FacetRow",

		NewPath: None,

		Classification: "TypeScriptProjection_Facet",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Facet::FacetKind",

		CanonicalName: "FacetKind",

		NewPath: None,

		Classification: "TypeScriptProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Facet::Facet",

		CanonicalName: "Facet",

		NewPath: None,

		Classification: "TypeScriptProjection_Facet",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Facet::Facets",

		CanonicalName: "Facets",

		NewPath: None,

		Classification: "TypeScriptProjection_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Facet::FacetCollection",

		CanonicalName: "Facets",

		NewPath: None,

		Classification: "Mapped_RenamePropagate_Collection_ModuleQualified",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Graph::ContainerGraph",

		CanonicalName: "ContainerGraph",

		NewPath: None,

		Classification: "TypeScriptProjection_Graph",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Kind::NoticeStatus",

		CanonicalName: "NoticeStatus",

		NewPath: None,

		Classification: "TypeScriptProjection_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Kind::NoticeId",

		CanonicalName: "NoticeID",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Semantic_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Kind::EntityId",

		CanonicalName: "EntityID",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Semantic_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Kind::NoticeKey",

		CanonicalName: "NoticeKey",

		NewPath: None,

		Classification: "TypeScriptProjection_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Kind::NoticeKind",

		CanonicalName: "NoticeKind",

		NewPath: None,

		Classification: "TypeScriptProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Kind::NoticePattern",

		CanonicalName: "NoticePattern",

		NewPath: None,

		Classification: "TypeScriptProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Kind::NoticeState",

		CanonicalName: "NoticeState",

		NewPath: None,

		Classification: "TypeScriptProjection_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Kind::NoticeAuthority",

		CanonicalName: "NoticeAuthority",

		NewPath: None,

		Classification: "TypeScriptProjection_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Kind::RelationMarker",

		CanonicalName: "RelationMarker",

		NewPath: None,

		Classification: "TypeScriptProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Kind::RuleFields",

		CanonicalName: "RuleFields",

		NewPath: None,

		Classification: "TypeScriptProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Kind::OriginFields",

		CanonicalName: "OriginFields",

		NewPath: None,

		Classification: "TypeScriptProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Kind::ContextFields",

		CanonicalName: "ContextFields",

		NewPath: None,

		Classification: "TypeScriptProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Kind::LinkFields",

		CanonicalName: "LinkFields",

		NewPath: None,

		Classification: "TypeScriptProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Kind::AbilityFields",

		CanonicalName: "AbilityFields",

		NewPath: None,

		Classification: "TypeScriptProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Kind::ViewFields",

		CanonicalName: "ViewFields",

		NewPath: None,

		Classification: "TypeScriptProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Kind::StoreFields",

		CanonicalName: "StoreFields",

		NewPath: None,

		Classification: "TypeScriptProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Kind::LayoutFields",

		CanonicalName: "LayoutFields",

		NewPath: None,

		Classification: "TypeScriptProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Kind::WireFields",

		CanonicalName: "WireFields",

		NewPath: None,

		Classification: "TypeScriptProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Kind::ShapeFields",

		CanonicalName: "ShapeFields",

		NewPath: None,

		Classification: "TypeScriptProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Kind::NoFacets",

		CanonicalName: "NoFacets",

		NewPath: None,

		Classification: "TypeScriptProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Kind::Kind",

		CanonicalName: "Kind",

		NewPath: None,

		Classification: "TypeScriptProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Kind::KindOf",

		CanonicalName: "KindOf",

		NewPath: None,

		Classification: "TypeScriptProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Link::RelationKind",

		CanonicalName: "RelationKind",

		NewPath: None,

		Classification: "TypeScriptProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Link::RelationSubject",

		CanonicalName: "RelationSubject",

		NewPath: None,

		Classification: "TypeScriptProjection_Link",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Link::Link",

		CanonicalName: "Link",

		NewPath: None,

		Classification: "TypeScriptProjection_Link",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Link::Edge",

		CanonicalName: "Link",

		NewPath: None,

		Classification: "CoreLinkAlias",

		Dependencies: &[],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "Edge",

			OldType: "Edge",

			NewName: "Link",

			NewType: "Link",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Canonical alias: the old type name resolves to the canonical owner type.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Link::ContainsLink",

		CanonicalName: "ContainsLink",

		NewPath: None,

		Classification: "TypeScriptProjection_Link",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Link::PartOfLink",

		CanonicalName: "PartOfLink",

		NewPath: None,

		Classification: "TypeScriptProjection_Link",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Measurement::ContainerUnit",

		CanonicalName: "ContainerUnit",

		NewPath: None,

		Classification: "TypeScriptProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Measurement::ContainerCount",

		CanonicalName: "ContainerCount",

		NewPath: None,

		Classification: "TypeScriptProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Measurement::ContainerWeight",

		CanonicalName: "ContainerWeight",

		NewPath: None,

		Classification: "TypeScriptProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Measurement::ContainerDimension",

		CanonicalName: "ContainerDimension",

		NewPath: None,

		Classification: "TypeScriptProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Measurement::ContainerRatio",

		CanonicalName: "ContainerRatio",

		NewPath: None,

		Classification: "TypeScriptProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Measurement::ContainerQuantity",

		CanonicalName: "ContainerQuantity",

		NewPath: None,

		Classification: "TypeScriptProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Measurement::ContainerRate",

		CanonicalName: "ContainerRate",

		NewPath: None,

		Classification: "TypeScriptProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Measurement::ContainerScore",

		CanonicalName: "ContainerScore",

		NewPath: None,

		Classification: "TypeScriptProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Measurement::ContainerRange",

		CanonicalName: "ContainerRange",

		NewPath: None,

		Classification: "TypeScriptProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Measurement::ContainerDelta",

		CanonicalName: "ContainerDelta",

		NewPath: None,

		Classification: "TypeScriptProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Measurement::ContainerMeasure",

		CanonicalName: "ContainerMeasure",

		NewPath: None,

		Classification: "TypeScriptProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Measurement::MeasureFields",

		CanonicalName: "ContainerMeasure",

		NewPath: None,

		Classification: "CoreSlotAlias",

		Dependencies: &["ContainerMeasure"],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "MeasureFields",

			OldType: "MeasureFields",

			NewName: "ContainerMeasure",

			NewType: "ContainerMeasure",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Kind::Measure = ContainerMeasure typed fields; MeasureFields removed in task-79; canonical alias only.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Placeholder::PlaceholderState",

		CanonicalName: "PlaceholderState",

		NewPath: None,

		Classification: "TypeScriptProjection_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Placeholder::PlaceholderFields",

		CanonicalName: "PlaceholderFields",

		NewPath: None,

		Classification: "TypeScriptProjection_Placeholder",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Placeholder::PlaceholderKind",

		CanonicalName: "PlaceholderKind",

		NewPath: None,

		Classification: "TypeScriptProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Placeholder::Placeholder",

		CanonicalName: "Placeholder",

		NewPath: None,

		Classification: "TypeScriptProjection_Placeholder",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Ontology::Capabilities::TypeRole",

		CanonicalName: "TypeRole",

		NewPath: None,

		Classification: "TypeScriptProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Ontology::Capabilities::Capability",

		CanonicalName: "Capability",

		NewPath: None,

		Classification: "TypeScriptProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Ontology::Classification::TypeFamily",

		CanonicalName: "TypeFamily",

		NewPath: None,

		Classification: "TypeScriptProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Ontology::Classification::TypeCategory",

		CanonicalName: "TypeCategory",

		NewPath: None,

		Classification: "TypeScriptProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Ontology::Classification::MetaType",

		CanonicalName: "MetaType",

		NewPath: None,

		Classification: "TypeScriptProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Ontology::Descriptor::TypeField",

		CanonicalName: "TypeField",

		NewPath: None,

		Classification: "TypeScriptProjection_Field",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Ontology::Descriptor::SlotDescriptor",

		CanonicalName: "SlotDescriptor",

		NewPath: None,

		Classification: "TypeScriptProjection_Slot",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Ontology::Descriptor::FieldDescriptor",

		CanonicalName: "TypeField",

		NewPath: None,

		Classification: "Mapped_RenamePropagate_Field_ModuleQualified",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Ontology::Descriptor::TypeDescriptorBody",

		CanonicalName: "TypeDescriptorRow",

		NewPath: None,

		Classification: "Mapped_RenamePropagate_Container_ModuleQualified",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Ontology::Descriptor::TypeDescriptorKind",

		CanonicalName: "TypeDescriptorKind",

		NewPath: None,

		Classification: "TypeScriptProjection_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Ontology::Descriptor::TypeDescriptor",

		CanonicalName: "TypeDescriptor",

		NewPath: None,

		Classification: "TypeScriptProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Ontology::Descriptor::TypeSchema",

		CanonicalName: "TypeSchema",

		NewPath: None,

		Classification: "TypeScriptProjection_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Ontology::Identity::TypeID",

		CanonicalName: "TypeID",

		NewPath: None,

		Classification: "TypeScriptProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Ontology::Identity::FamilyID",

		CanonicalName: "FamilyID",

		NewPath: None,

		Classification: "TypeScriptProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Ontology::Instances::TypeInstance",

		CanonicalName: "TypeInstance",

		NewPath: None,

		Classification: "TypeScriptProjection_Instance",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Ontology::Instances::TypeSchema",

		CanonicalName: "TypeSchema",

		NewPath: None,

		Classification: "TypeScriptProjection_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Ontology::Registry::TypeRegistry",

		CanonicalName: "TypeRegistry",

		NewPath: None,

		Classification: "TypeScriptProjection_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Ontology::Relations::TypeRelation",

		CanonicalName: "TypeRelation",

		NewPath: None,

		Classification: "TypeScriptProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Ontology::Relations::TypeLink",

		CanonicalName: "TypeLink",

		NewPath: None,

		Classification: "TypeScriptProjection_Link",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Ontology::Relations::TypeGraph",

		CanonicalName: "TypeGraph",

		NewPath: None,

		Classification: "TypeScriptProjection_Graph",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Ontology::UniversalType::UniversalTypeBody",

		CanonicalName: "UniversalTypeRow",

		NewPath: None,

		Classification: "Mapped_RenamePropagate_Container_ModuleQualified",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Ontology::UniversalType::UniversalTypeKind",

		CanonicalName: "UniversalTypeKind",

		NewPath: None,

		Classification: "TypeScriptProjection_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Ontology::UniversalType::UniversalType",

		CanonicalName: "UniversalType",

		NewPath: None,

		Classification: "TypeScriptProjection_Universal",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::TypeScript::Interface::Ontology::Validation::OntologyValidation",

		CanonicalName: "OntologyValidation",

		NewPath: None,

		Classification: "TypeScriptProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Notice::SurfaceDescriptor",

		CanonicalName: "SurfaceDescriptor",

		NewPath: None,

		Classification: "CoreSurfaceAlias",

		Dependencies: &["Notice", "SurfaceKind", "SurfaceDescriptorRow"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Notice::TypeShape",

		CanonicalName: "TypeShape",

		NewPath: None,

		Classification: "CoreTypeShapeAlias",

		Dependencies: &["Notice", "TypeShapeKind", "TypeShapeRow"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Notice::Gap",

		CanonicalName: "Gap",

		NewPath: None,

		Classification: "CoreSurfaceAlias",

		Dependencies: &["Notice", "GapKind", "GapRow"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Notice::Handler",

		CanonicalName: "SurfaceDescriptor",

		NewPath: None,

		Classification: "NoticeDomainRemoved",

		Dependencies: &[
			"SurfaceDescriptor",
			"SurfaceKind",
			"FunctionalityFamily",
		],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "Handler",

			OldType: "Handler",

			NewName: "SurfaceDescriptor",

			NewType: "SurfaceDescriptor",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Duplicate Surface-shaped domain subject/alias folded into SurfaceKind + FunctionalityFamily; canonical row is SurfaceDescriptor = Notice<SurfaceKind>.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Common::Notice::Effect",

		CanonicalName: "Effect",

		NewPath: None,

		Classification: "CoreNoticeDomain_Container",

		Dependencies: &["Notice", "Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Notice::Provider",

		CanonicalName: "SurfaceDescriptor",

		NewPath: None,

		Classification: "NoticeDomainRemoved",

		Dependencies: &[
			"SurfaceDescriptor",
			"SurfaceKind",
			"FunctionalityFamily",
		],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "Provider",

			OldType: "Provider",

			NewName: "SurfaceDescriptor",

			NewType: "SurfaceDescriptor",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Duplicate Surface-shaped domain subject/alias folded into SurfaceKind + FunctionalityFamily; canonical row is SurfaceDescriptor = Notice<SurfaceKind>.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Common::Notice::State",

		CanonicalName: "SurfaceDescriptor",

		NewPath: None,

		Classification: "NoticeDomainRemoved",

		Dependencies: &[
			"SurfaceDescriptor",
			"SurfaceKind",
			"FunctionalityFamily",
		],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "State",

			OldType: "State",

			NewName: "SurfaceDescriptor",

			NewType: "SurfaceDescriptor",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Duplicate Surface-shaped domain subject/alias folded into SurfaceKind + FunctionalityFamily; canonical row is SurfaceDescriptor = Notice<SurfaceKind>.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Common::Notice::ObjectHandle",

		CanonicalName: "SurfaceDescriptor",

		NewPath: None,

		Classification: "NoticeDomainRemoved",

		Dependencies: &[
			"SurfaceDescriptor",
			"SurfaceKind",
			"FunctionalityFamily",
		],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "ObjectHandle",

			OldType: "ObjectHandle",

			NewName: "SurfaceDescriptor",

			NewType: "SurfaceDescriptor",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Duplicate Surface-shaped domain subject/alias folded into SurfaceKind + FunctionalityFamily; canonical row is SurfaceDescriptor = Notice<SurfaceKind>.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Common::Notice::Command",

		CanonicalName: "SurfaceDescriptor",

		NewPath: None,

		Classification: "NoticeDomainRemoved",

		Dependencies: &[
			"SurfaceDescriptor",
			"SurfaceKind",
			"FunctionalityFamily",
		],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "Command",

			OldType: "Command",

			NewName: "SurfaceDescriptor",

			NewType: "SurfaceDescriptor",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Duplicate Surface-shaped domain subject/alias folded into SurfaceKind + FunctionalityFamily; canonical row is SurfaceDescriptor = Notice<SurfaceKind>.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Common::Notice::WebviewMessage",

		CanonicalName: "SurfaceDescriptor",

		NewPath: None,

		Classification: "NoticeDomainRemoved",

		Dependencies: &[
			"SurfaceDescriptor",
			"SurfaceKind",
			"FunctionalityFamily",
		],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "WebviewMessage",

			OldType: "WebviewMessage",

			NewName: "SurfaceDescriptor",

			NewType: "SurfaceDescriptor",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Duplicate Surface-shaped domain subject/alias folded into SurfaceKind + FunctionalityFamily; canonical row is SurfaceDescriptor = Notice<SurfaceKind>.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Common::Notice::ExternalProtocol",

		CanonicalName: "SurfaceDescriptor",

		NewPath: None,

		Classification: "NoticeDomainRemoved",

		Dependencies: &[
			"SurfaceDescriptor",
			"SurfaceKind",
			"FunctionalityFamily",
		],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "ExternalProtocol",

			OldType: "ExternalProtocol",

			NewName: "SurfaceDescriptor",

			NewType: "SurfaceDescriptor",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Duplicate Surface-shaped domain subject/alias folded into SurfaceKind + FunctionalityFamily; canonical row is SurfaceDescriptor = Notice<SurfaceKind>.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Common::Notice::Derivation",

		CanonicalName: "SurfaceDescriptor",

		NewPath: None,

		Classification: "NoticeDomainRemoved",

		Dependencies: &[
			"SurfaceDescriptor",
			"SurfaceKind",
			"FunctionalityFamily",
		],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "Derivation",

			OldType: "Derivation",

			NewName: "SurfaceDescriptor",

			NewType: "SurfaceDescriptor",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Duplicate Surface-shaped domain subject/alias folded into SurfaceKind + FunctionalityFamily; canonical row is SurfaceDescriptor = Notice<SurfaceKind>.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Common::Notice::Local",

		CanonicalName: "SurfaceDescriptor",

		NewPath: None,

		Classification: "NoticeDomainRemoved",

		Dependencies: &[
			"SurfaceDescriptor",
			"SurfaceKind",
			"FunctionalityFamily",
		],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "Local",

			OldType: "Local",

			NewName: "SurfaceDescriptor",

			NewType: "SurfaceDescriptor",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Duplicate Surface-shaped domain subject/alias folded into SurfaceKind + FunctionalityFamily; canonical row is SurfaceDescriptor = Notice<SurfaceKind>.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Common::Notice::Process",

		CanonicalName: "Process",

		NewPath: None,

		Classification: "CoreNoticeDomain_Container",

		Dependencies: &["Notice", "Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Notice::Composition",

		CanonicalName: "Composition",

		NewPath: None,

		Classification: "CoreNoticeDomain_Container",

		Dependencies: &["Notice", "Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Notice::Knowledge",

		CanonicalName: "Knowledge",

		NewPath: None,

		Classification: "CoreNoticeDomain_Container",

		Dependencies: &["Notice", "Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Notice::Buffer",

		CanonicalName: "SurfaceDescriptor",

		NewPath: None,

		Classification: "NoticeDomainRemoved",

		Dependencies: &[
			"SurfaceDescriptor",
			"SurfaceKind",
			"FunctionalityFamily",
		],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "Buffer",

			OldType: "Buffer",

			NewName: "SurfaceDescriptor",

			NewType: "SurfaceDescriptor",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Duplicate Surface-shaped domain subject/alias folded into SurfaceKind + FunctionalityFamily; canonical row is SurfaceDescriptor = Notice<SurfaceKind>.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Common::Notice::Catalog",

		CanonicalName: "SurfaceDescriptor",

		NewPath: None,

		Classification: "NoticeDomainRemoved",

		Dependencies: &[
			"SurfaceDescriptor",
			"SurfaceKind",
			"FunctionalityFamily",
		],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "Catalog",

			OldType: "Catalog",

			NewName: "SurfaceDescriptor",

			NewType: "SurfaceDescriptor",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Duplicate Surface-shaped domain subject/alias folded into SurfaceKind + FunctionalityFamily; canonical row is SurfaceDescriptor = Notice<SurfaceKind>.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Common::Notice::Graph",

		CanonicalName: "SurfaceDescriptor",

		NewPath: None,

		Classification: "NoticeDomainRemoved",

		Dependencies: &[
			"SurfaceDescriptor",
			"SurfaceKind",
			"FunctionalityFamily",
		],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "Graph",

			OldType: "Graph",

			NewName: "SurfaceDescriptor",

			NewType: "SurfaceDescriptor",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Duplicate Surface-shaped domain subject/alias folded into SurfaceKind + FunctionalityFamily; canonical row is SurfaceDescriptor = Notice<SurfaceKind>.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Common::NoticeSupport::SlotPreset",

		CanonicalName: "SlotPreset",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::NoticeSupport::Test::SamplePreset",

		CanonicalName: "SamplePreset",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Surface::Inventory::RowSlots",

		CanonicalName: "RowSlots",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
];
