//! # Carrier::Ontology::Migration::Manifest::CommonCore: Element/Common (core Notice/Surface/Ontology + TS Container/Ontology projections) declaration shard
//!
//! ## Contract
//!
//! - Static authored migration rows for first-party type declarations owned by
//!   Element/Common (core Notice/Surface/Ontology + TS Container/Ontology
//!   projections).
//! - Rows are typed `MigrationEntry` values referencing classification groups
//!   in `Classification::GROUPS`.
//!
//! ## Limits
//!
//! - Data only; registry/validation live in Registry/Validation.
use super::super::Entry::{
	DeclarationKind,
	DeclarationOrigin,
	FieldChange,
	FieldTransitionRow,
	MigrationEntry,
};

const P0: &str = "Element/Common/Configuration/Source/Notice.rs";

const P1: &str = "Element/Common/Configuration/Source/NoticeSupport.rs";

const P2: &str = "Element/Common/Configuration/Source/Surface/Channel.rs";

const P3: &str = "Element/Common/Configuration/Source/Surface/Descriptor.rs";

const P4: &str = "Element/Common/Configuration/Source/Surface/Effect.rs";

const P5: &str = "Element/Common/Configuration/Source/Surface/Facet.rs";

const P6: &str = "Element/Common/Configuration/Source/Surface/Gap/Graph.rs";

const P7: &str = "Element/Common/Configuration/Source/Surface/Gap.rs";

const P8: &str = "Element/Common/Configuration/Source/Surface/Inventory.rs";

const P9: &str = "Element/Common/Configuration/Source/Surface/Kind.rs";

const P10: &str = "Element/Common/Configuration/Source/Surface/Knowledge.rs";

const P11: &str = "Element/Common/Configuration/Source/Surface/Mapping.rs";

const P12: &str = "Element/Common/Configuration/Source/Surface/Measurement.rs";

const P13: &str = "Element/Common/Configuration/Source/Surface/Pattern.rs";

const P14: &str = "Element/Common/Configuration/Source/Surface/Process.rs";

const P15: &str = "Element/Common/Configuration/Source/Surface/Project.rs";

const P16: &str = "Element/Common/Configuration/Source/Surface/Report.rs";

const P17: &str = "Element/Common/Configuration/Source/Surface/Runtime.rs";

const P18: &str = "Element/Common/Configuration/Source/Surface/State.rs";

const P19: &str =
	"Element/Common/Configuration/Source/Surface/TypeShape/Description.rs";

const P20: &str =
	"Element/Common/Configuration/Source/Surface/TypeShape/Fact.rs";

const P21: &str = "Element/Common/Configuration/Source/Surface/TypeShape.rs";

const P22: &str = "Element/Common/TypeScript/Interface/Container/Atom.ts";

const P23: &str = "Element/Common/TypeScript/Interface/Container/Carrier.ts";

const P24: &str = "Element/Common/TypeScript/Interface/Container/Channel.ts";

const P25: &str = "Element/Common/TypeScript/Interface/Container/Container.ts";

const P26: &str = "Element/Common/TypeScript/Interface/Container/Entity.ts";

const P27: &str = "Element/Common/TypeScript/Interface/Container/Facet.ts";

const P28: &str = "Element/Common/TypeScript/Interface/Container/Graph.ts";

const P29: &str = "Element/Common/TypeScript/Interface/Container/Kind.ts";

const P30: &str = "Element/Common/TypeScript/Interface/Container/Link.ts";

const P31: &str =
	"Element/Common/TypeScript/Interface/Container/Measurement.ts";

const P32: &str =
	"Element/Common/TypeScript/Interface/Container/Placeholder.ts";

const P33: &str =
	"Element/Common/TypeScript/Interface/Ontology/Capabilities.ts";

const P34: &str =
	"Element/Common/TypeScript/Interface/Ontology/Classification.ts";

const P35: &str = "Element/Common/TypeScript/Interface/Ontology/Descriptor.ts";

const P36: &str = "Element/Common/TypeScript/Interface/Ontology/Identity.ts";

const P37: &str = "Element/Common/TypeScript/Interface/Ontology/Instances.ts";

const P38: &str = "Element/Common/TypeScript/Interface/Ontology/Registry.ts";

const P39: &str = "Element/Common/TypeScript/Interface/Ontology/Relations.ts";

const P40: &str =
	"Element/Common/TypeScript/Interface/Ontology/UniversalType.ts";

const P41: &str = "Element/Common/TypeScript/Interface/Ontology/Validation.ts";

const P42: &str = "Element/Common/Configuration/Source/NoticeSupport.rs";

const P43: &str = "Element/Common/Configuration/Source/Surface/Inventory.rs";

pub static ENTRIES: &[MigrationEntry::Struct] = &[
	MigrationEntry::Struct {
		ID: "Common::Notice::EffectKind",

		CanonicalName: "EffectKind",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreNoticeKind",

		Dependencies: &["Kind", "Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::NoticeSupport::NoticeAuthorityKind::Enum",

		CanonicalName: "Enum",

		OldPath: P1,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_MacroGenerated_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::NoticeSupport::NoticeAbilityKind::Enum",

		CanonicalName: "Enum",

		OldPath: P1,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_MacroGenerated_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::NoticeSupport::NoticeViewKind::Enum",

		CanonicalName: "Enum",

		OldPath: P1,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_MacroGenerated_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::NoticeSupport::NoticeStoreKind::Enum",

		CanonicalName: "Enum",

		OldPath: P1,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_MacroGenerated_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::NoticeSupport::NoticeLayoutKind::Enum",

		CanonicalName: "Enum",

		OldPath: P1,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_MacroGenerated_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::NoticeSupport::NoticeWireKind::Enum",

		CanonicalName: "Enum",

		OldPath: P1,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_MacroGenerated_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::NoticeSupport::Fact",

		CanonicalName: "Fact",

		OldPath: P1,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::NoticeSupport::Upstream",

		CanonicalName: "Upstream",

		OldPath: P1,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::NoticeSupport::NoticeSet",

		CanonicalName: "NoticeSet",

		OldPath: P1,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::NoticeSupport::NoticeList",

		CanonicalName: "NoticeList",

		OldPath: P1,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::NoticeSupport::NoticePipeline",

		CanonicalName: "NoticePipeline",

		OldPath: P1,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::NoticeSupport::NoticeAny",

		CanonicalName: "NoticeAny",

		OldPath: P1,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::NoticeSupport::NoticeEither",

		CanonicalName: "NoticeEither",

		OldPath: P1,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::NoticeSupport::NoticeTuple",

		CanonicalName: "NoticeTuple",

		OldPath: P1,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::NoticeSupport::NoticeVisitor",

		CanonicalName: "NoticeVisitor",

		OldPath: P1,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::NoticeSupport::NoticeGate",

		CanonicalName: "NoticeGate",

		OldPath: P1,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::NoticeSupport::NoticeValidator",

		CanonicalName: "NoticeValidator",

		OldPath: P1,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::NoticeSupport::NoticeProjection",

		CanonicalName: "NoticeProjection",

		OldPath: P1,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::NoticeSupport::NoticeCompositionView",

		CanonicalName: "NoticeCompositionView",

		OldPath: P1,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::NoticeSupport::NoticeChannelGate",

		CanonicalName: "NoticeChannelGate",

		OldPath: P1,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::NoticeSupport::NoticeChannelValidator",

		CanonicalName: "NoticeChannelValidator",

		OldPath: P1,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::NoticeSupport::Test::SampleKind",

		CanonicalName: "SampleKind",

		OldPath: P1,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::Channel::ChannelDirection::Enum",

		CanonicalName: "Enum",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_MacroGenerated_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::Channel::ChannelScope::Enum",

		CanonicalName: "Enum",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_MacroGenerated_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::Channel::ChannelRetention::Enum",

		CanonicalName: "Enum",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_MacroGenerated_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::Channel::ChannelBackpressure::Enum",

		CanonicalName: "Enum",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_MacroGenerated_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::Channel::ChannelAck::Enum",

		CanonicalName: "Enum",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_MacroGenerated_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::Channel::ChannelDispatch::Enum",

		CanonicalName: "Enum",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_MacroGenerated_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::Channel::ChannelPolicy::Enum",

		CanonicalName: "Enum",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_MacroGenerated_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::Channel::ChannelFilter::Enum",

		CanonicalName: "Enum",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_MacroGenerated_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::Channel::ChannelSubscriber::Enum",

		CanonicalName: "Enum",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_MacroGenerated_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::Channel::ChannelCodec::Enum",

		CanonicalName: "Enum",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_MacroGenerated_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::Channel::ChannelTable::Enum",

		CanonicalName: "Enum",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_MacroGenerated_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::Descriptor::Struct",

		CanonicalName: "SurfaceDescriptorRow",

		OldPath: P3,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Common::Surface::Descriptor::Seed",

		CanonicalName: "DescriptorSeed",

		OldPath: P3,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreDescriptorSeed",

		Dependencies: &["SurfaceDescriptorRow"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::Effect::Row",

		CanonicalName: "EffectRow",

		OldPath: P4,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Common::Surface::Effect::EffectRow",

		CanonicalName: "EffectRow",

		OldPath: P4,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreSurfaceRow",

		Dependencies: &["EffectKind", "Notice"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::Facet::FacetsCollection",

		CanonicalName: "Facets",

		OldPath: P5,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Common::Surface::Gap::Graph::Struct",

		CanonicalName: "GapGraphRow",

		OldPath: P6,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Graph_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::Gap::Graph::Counts",

		CanonicalName: "GapGraphCounts",

		OldPath: P6,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreGapGraphCounts",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::Gap::GapKind",

		CanonicalName: "GapKind",

		OldPath: P7,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::Gap::Step",

		CanonicalName: "Step",

		OldPath: P7,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::Gap::Row",

		CanonicalName: "GapRow",

		OldPath: P7,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Common::Surface::Gap::Gap",

		CanonicalName: "Gap",

		OldPath: P7,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreSurfaceAlias",

		Dependencies: &["Notice", "GapKind"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::Inventory::Row",

		CanonicalName: "Row",

		OldPath: P8,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::Inventory::InventoryKind",

		CanonicalName: "InventoryKind",

		OldPath: P8,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::Inventory::InventoryRow",

		CanonicalName: "InventoryRow",

		OldPath: P8,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::Inventory::SurfaceDescriptorBody",

		CanonicalName: "SurfaceDescriptorBody",

		OldPath: P8,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::Kind::Enum",

		CanonicalName: "SurfaceKind",

		OldPath: P9,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Common::Surface::Knowledge::Row",

		CanonicalName: "KnowledgeRow",

		OldPath: P10,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Common::Surface::Knowledge::KnowledgeRow",

		CanonicalName: "KnowledgeRow",

		OldPath: P10,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreSurfaceRow",

		Dependencies: &["KnowledgeKind", "Notice"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::Mapping::Owner::Enum",

		CanonicalName: "Enum",

		OldPath: P11,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_MacroGenerated_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::Mapping::ReplyPolicy::Enum",

		CanonicalName: "Enum",

		OldPath: P11,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_MacroGenerated_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::Mapping::EffectPolicy::Enum",

		CanonicalName: "Enum",

		OldPath: P11,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_MacroGenerated_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::Mapping::Guard::Enum",

		CanonicalName: "Enum",

		OldPath: P11,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_MacroGenerated_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::Mapping::SessionScope::Enum",

		CanonicalName: "Enum",

		OldPath: P11,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_MacroGenerated_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::Mapping::Direction::Enum",

		CanonicalName: "Enum",

		OldPath: P11,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_MacroGenerated_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::Mapping::Tier::Enum",

		CanonicalName: "Enum",

		OldPath: P11,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_MacroGenerated_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::Mapping::SurfaceRow",

		CanonicalName: "SurfaceRow",

		OldPath: P11,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Relation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::Measurement::Struct",

		CanonicalName: "SurfaceMeasurement",

		OldPath: P12,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Common::Surface::Pattern::Enum",

		CanonicalName: "SurfacePatternKind",

		OldPath: P13,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Common::Surface::Pattern::SurfacePattern",

		CanonicalName: "SurfacePattern",

		OldPath: P13,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreSurfaceTrait",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::Pattern::CommunicationPattern",

		CanonicalName: "CommunicationPattern",

		OldPath: P13,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreSurfaceTrait",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::Pattern::RequestResponse",

		CanonicalName: "RequestResponse",

		OldPath: P13,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreSurfacePatternMarker",

		Dependencies: &["SurfacePattern"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::Pattern::Notification",

		CanonicalName: "Notification",

		OldPath: P13,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreSurfacePatternMarker",

		Dependencies: &["SurfacePattern"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::Pattern::Event",

		CanonicalName: "Event",

		OldPath: P13,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreSurfacePatternMarker",

		Dependencies: &["SurfacePattern"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::Pattern::Stream",

		CanonicalName: "Stream",

		OldPath: P13,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreSurfacePatternMarker",

		Dependencies: &["SurfacePattern"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::Pattern::ProviderRegistration",

		CanonicalName: "ProviderRegistration",

		OldPath: P13,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreSurfacePatternMarker",

		Dependencies: &["SurfacePattern"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::Pattern::ObjectHandle",

		CanonicalName: "ObjectHandle",

		OldPath: P13,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreSurfacePatternMarker",

		Dependencies: &["SurfacePattern"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::Pattern::StateSnapshot",

		CanonicalName: "StateSnapshot",

		OldPath: P13,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreSurfacePatternMarker",

		Dependencies: &["SurfacePattern"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::Pattern::Effect",

		CanonicalName: "Effect",

		OldPath: P13,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreSurfacePatternMarker",

		Dependencies: &["SurfacePattern"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::Pattern::Callback",

		CanonicalName: "Callback",

		OldPath: P13,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreSurfacePatternMarker",

		Dependencies: &["SurfacePattern"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::Pattern::Command",

		CanonicalName: "Command",

		OldPath: P13,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreSurfacePatternMarker",

		Dependencies: &["SurfacePattern"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::Pattern::WebviewMessage",

		CanonicalName: "WebviewMessage",

		OldPath: P13,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreSurfacePatternMarker",

		Dependencies: &["SurfacePattern"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::Pattern::ExternalProtocol",

		CanonicalName: "ExternalProtocol",

		OldPath: P13,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreSurfacePatternMarker",

		Dependencies: &["SurfacePattern"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::Pattern::Derivation",

		CanonicalName: "Derivation",

		OldPath: P13,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreSurfacePatternMarker",

		Dependencies: &["SurfacePattern"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::Pattern::LocalOnly",

		CanonicalName: "LocalOnly",

		OldPath: P13,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreSurfacePatternMarker",

		Dependencies: &["SurfacePattern"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::Process::Row",

		CanonicalName: "ProcessRow",

		OldPath: P14,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Common::Surface::Process::ProcessRow",

		CanonicalName: "ProcessRow",

		OldPath: P14,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreSurfaceRow",

		Dependencies: &["ProcessKind", "Notice"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::Process::Coverage",

		CanonicalName: "Coverage",

		OldPath: P14,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::Process::Edges",

		CanonicalName: "Edges",

		OldPath: P14,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::Process::Stage",

		CanonicalName: "Stage",

		OldPath: P14,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::Process::Pipeline",

		CanonicalName: "Pipeline",

		OldPath: P14,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Composite",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::Project::Selector",

		CanonicalName: "Selector",

		OldPath: P15,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::Report::Struct",

		CanonicalName: "SurfaceReportRow",

		OldPath: P16,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::Runtime::Codec",

		CanonicalName: "Codec",

		OldPath: P17,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::Runtime::JsonCodec",

		CanonicalName: "JSONCodec",

		OldPath: P17,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::Runtime::OwnerGate",

		CanonicalName: "OwnerGate",

		OldPath: P17,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::Runtime::FixedOwnerGate",

		CanonicalName: "FixedOwnerGate",

		OldPath: P17,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::Runtime::Router",

		CanonicalName: "Router",

		OldPath: P17,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::Runtime::DescriptorRouter",

		CanonicalName: "DescriptorRouter",

		OldPath: P17,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::Runtime::EffectLedger",

		CanonicalName: "EffectLedger",

		OldPath: P17,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::Runtime::MemoryEffectLedger",

		CanonicalName: "MemoryEffectLedger",

		OldPath: P17,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::Runtime::Gate",

		CanonicalName: "Gate",

		OldPath: P17,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::Runtime::DescriptorGate",

		CanonicalName: "DescriptorGate",

		OldPath: P17,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::Runtime::Diagnostics",

		CanonicalName: "Diagnostics",

		OldPath: P17,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::Runtime::Surface",

		CanonicalName: "Surface",

		OldPath: P17,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::Runtime::Bridge",

		CanonicalName: "Bridge",

		OldPath: P17,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::State::Implementation::Enum",

		CanonicalName: "Enum",

		OldPath: P18,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_MacroGenerated_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::State::Verification::Enum",

		CanonicalName: "Enum",

		OldPath: P18,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_MacroGenerated_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::TypeShape::Description::ShapeDescriptionKind::Enum",

		CanonicalName: "Enum",

		OldPath: P19,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_MacroGenerated_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::TypeShape::Description::TypeRef",

		CanonicalName: "TypeRef",

		OldPath: P19,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Relation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::TypeShape::Description::ShapeDescriptionMember",

		CanonicalName: "ShapeDescriptionMember",

		OldPath: P19,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Field",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::TypeShape::Description::ShapeDescription",

		CanonicalName: "ShapeDescription",

		OldPath: P19,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::TypeShape::Description::CoreType::Enum",

		CanonicalName: "Enum",

		OldPath: P19,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_MacroGenerated_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::TypeShape::Description::Visitor",

		CanonicalName: "Visitor",

		OldPath: P19,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::TypeShape::Description::DescriptionCatalog",

		CanonicalName: "DescriptionCatalog",

		OldPath: P19,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::TypeShape::Fact::ShapeCategory::Enum",

		CanonicalName: "Enum",

		OldPath: P20,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_MacroGenerated_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::TypeShape::Fact::DeclarationFact",

		CanonicalName: "DeclarationFact",

		OldPath: P20,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::TypeShape::Fact::ProtocolMethodFact",

		CanonicalName: "ProtocolMethodFact",

		OldPath: P20,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::TypeShape::Fact::ProtocolShapeFact",

		CanonicalName: "ProtocolShapeFact",

		OldPath: P20,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::TypeShape::Fact::CommandFact",

		CanonicalName: "CommandFact",

		OldPath: P20,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::TypeShape::Fact::ContextKeyFact",

		CanonicalName: "ContextKeyFact",

		OldPath: P20,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::TypeShape::Fact::ProviderFact",

		CanonicalName: "ProviderFact",

		OldPath: P20,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::TypeShape::Fact::ObjectFact",

		CanonicalName: "ObjectFact",

		OldPath: P20,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::TypeShape::Fact::ContributionFact",

		CanonicalName: "ContributionFact",

		OldPath: P20,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::TypeShape::Fact::WireFact",

		CanonicalName: "WireFact",

		OldPath: P20,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::TypeShape::Fact::EventFact",

		CanonicalName: "EventFact",

		OldPath: P20,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::TypeShape::Fact::StateFact",

		CanonicalName: "StateFact",

		OldPath: P20,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::TypeShape::Fact::EffectFact",

		CanonicalName: "EffectFact",

		OldPath: P20,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::TypeShape::Fact::HandleFact",

		CanonicalName: "HandleFact",

		OldPath: P20,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::TypeShape::Fact::DerivationFact",

		CanonicalName: "DerivationFact",

		OldPath: P20,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::TypeShape::Fact::BuildProfileShapeFact",

		CanonicalName: "BuildProfileShapeFact",

		OldPath: P20,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::TypeShape::Fact::VersionShapeFact",

		CanonicalName: "VersionShapeFact",

		OldPath: P20,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::TypeShape::Fact::ShapeFact",

		CanonicalName: "ShapeFact",

		OldPath: P20,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::TypeShape::Fact::ShapeMapping",

		CanonicalName: "ShapeMapping",

		OldPath: P20,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Relation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::TypeShape::Fact::ShapeFactCatalog",

		CanonicalName: "ShapeFactCatalog",

		OldPath: P20,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::TypeShape::Fact::ShapeDiff",

		CanonicalName: "ShapeDiff",

		OldPath: P20,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::TypeShape::Fact::CompatibilityOverlay",

		CanonicalName: "CompatibilityOverlay",

		OldPath: P20,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::TypeShape::TypeKind::Enum",

		CanonicalName: "Enum",

		OldPath: P21,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_MacroGenerated_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::TypeShape::DeclarationKind::Enum",

		CanonicalName: "Enum",

		OldPath: P21,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_MacroGenerated_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::TypeShape::MemberKind::Enum",

		CanonicalName: "Enum",

		OldPath: P21,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_MacroGenerated_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::TypeShape::Optionality::Enum",

		CanonicalName: "Enum",

		OldPath: P21,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_MacroGenerated_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::TypeShape::TypeRef",

		CanonicalName: "TypeRef",

		OldPath: P21,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Relation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::TypeShape::TypeMember",

		CanonicalName: "TypeMember",

		OldPath: P21,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Field",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::TypeShape::TypeParameter",

		CanonicalName: "TypeParameter",

		OldPath: P21,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Field",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::TypeShape::TypeArgument",

		CanonicalName: "TypeArgument",

		OldPath: P21,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Field",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::TypeShape::UnionCase",

		CanonicalName: "UnionCase",

		OldPath: P21,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::TypeShape::Overload",

		CanonicalName: "Overload",

		OldPath: P21,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::TypeShape::EventType",

		CanonicalName: "EventType",

		OldPath: P21,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::TypeShape::ThenableType",

		CanonicalName: "ThenableType",

		OldPath: P21,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::TypeShape::URIType",

		CanonicalName: "URIType",

		OldPath: P21,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::TypeShape::BytesType",

		CanonicalName: "BytesType",

		OldPath: P21,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::TypeShape::DisposableType",

		CanonicalName: "DisposableType",

		OldPath: P21,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::TypeShape::CancellationTokenType",

		CanonicalName: "CancellationTokenType",

		OldPath: P21,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::TypeShape::Namespace",

		CanonicalName: "Namespace",

		OldPath: P21,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Namespace",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::TypeShape::GenericBinding",

		CanonicalName: "GenericBinding",

		OldPath: P21,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Link",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::TypeShape::TypeSignature",

		CanonicalName: "TypeSignature",

		OldPath: P21,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::TypeShape::Sample",

		CanonicalName: "Sample",

		OldPath: P21,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::TypeShape::Parse::Struct",

		CanonicalName: "TypeShapeRow",

		OldPath: P21,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreTypeShapeRow",

		Dependencies: &["TypeShape", "Notice"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::TypeShape::Parse::Row",

		CanonicalName: "TypeShapeRow",

		OldPath: P21,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreTypeShapeRow",

		Dependencies: &["TypeShape", "Notice"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::TypeShape::Parse::TypeShape",

		CanonicalName: "TypeShape",

		OldPath: P21,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreTypeShapeAlias",

		Dependencies: &["Notice", "TypeShapeKind"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::TypeShape::Parse::TypeShapeKindOf",

		CanonicalName: "TypeShapeKindOf",

		OldPath: P21,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreSurfaceTrait",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Atom::AtomValue",

		CanonicalName: "AtomValue",

		OldPath: P22,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Atom::Atom",

		CanonicalName: "Atom",

		OldPath: P22,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Atom::AtomKind",

		CanonicalName: "AtomKind",

		OldPath: P22,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Carrier::Sort",

		CanonicalName: "Sort",

		OldPath: P23,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Carrier::EntitySort",

		CanonicalName: "EntitySort",

		OldPath: P23,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Carrier::UniverseSort",

		CanonicalName: "UniverseSort",

		OldPath: P23,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Carrier::UniverseBody",

		CanonicalName: "UniverseFields",

		OldPath: P23,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Mapped_RenamePropagate_Container_ModuleQualified",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Carrier::UniverseKind",

		CanonicalName: "UniverseKind",

		OldPath: P23,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Carrier::Universe",

		CanonicalName: "Universe",

		OldPath: P23,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Universal",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Carrier::CarrierMap",

		CanonicalName: "CarrierMap",

		OldPath: P23,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Carrier::Carrier",

		CanonicalName: "Carrier",

		OldPath: P23,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Universal",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Carrier::Term",

		CanonicalName: "Term",

		OldPath: P23,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Channel::ChannelKind",

		CanonicalName: "ChannelKind",

		OldPath: P24,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Channel::Channel",

		CanonicalName: "Channel",

		OldPath: P24,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Channel::NoticeChannel",

		CanonicalName: "Channel",

		OldPath: P24,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Mapped_RenamePropagate_Channel_ModuleQualified",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Channel::NoticeChannelRoute",

		CanonicalName: "NoticeChannelRoute",

		OldPath: P24,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Channel::NoticeChannelDelivery",

		CanonicalName: "NoticeChannelDelivery",

		OldPath: P24,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Channel::ChannelSubject",

		CanonicalName: "ChannelSubject",

		OldPath: P24,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Channel::ChannelNotice",

		CanonicalName: "ChannelNotice",

		OldPath: P24,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Notice",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Container::Container",

		CanonicalName: "Container",

		OldPath: P25,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Container::Notice",

		CanonicalName: "Container",

		OldPath: P25,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Container::Row",

		CanonicalName: "Container",

		OldPath: P25,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Container::ContainerReference",

		CanonicalName: "ContainerRef",

		OldPath: P25,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Mapped_RenamePropagate_Relation_ModuleQualified",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Container::ContainerBody",

		CanonicalName: "ContainerFields",

		OldPath: P25,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Mapped_RenamePropagate_Container_ModuleQualified",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Container::ContainerKind",

		CanonicalName: "ContainerKind",

		OldPath: P25,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Container::Nest",

		CanonicalName: "Nest",

		OldPath: P25,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Container::ContainerId",

		CanonicalName: "ContainerID",

		OldPath: P25,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Semantic_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Container::ContainerRowMeasure",

		CanonicalName: "ContainerRowMeasure",

		OldPath: P25,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Container::ContainerRowStatus",

		CanonicalName: "ContainerRowStatus",

		OldPath: P25,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Entity::Entity",

		CanonicalName: "Entity",

		OldPath: P26,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Entity",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Entity::UniversalEntity",

		CanonicalName: "UniversalEntity",

		OldPath: P26,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Entity",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Facet::NoticeFacet",

		CanonicalName: "NoticeFacet",

		OldPath: P27,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Facet",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Facet::FacetRow",

		CanonicalName: "FacetRow",

		OldPath: P27,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Facet",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Facet::FacetKind",

		CanonicalName: "FacetKind",

		OldPath: P27,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Facet::Facet",

		CanonicalName: "Facet",

		OldPath: P27,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Facet",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Facet::Facets",

		CanonicalName: "Facets",

		OldPath: P27,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Facet::FacetCollection",

		CanonicalName: "Facets",

		OldPath: P27,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Mapped_RenamePropagate_Collection_ModuleQualified",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Graph::ContainerGraph",

		CanonicalName: "ContainerGraph",

		OldPath: P28,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Graph",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Kind::NoticeStatus",

		CanonicalName: "NoticeStatus",

		OldPath: P29,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Kind::NoticeId",

		CanonicalName: "NoticeID",

		OldPath: P29,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Semantic_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Kind::EntityId",

		CanonicalName: "EntityID",

		OldPath: P29,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Semantic_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Kind::NoticeKey",

		CanonicalName: "NoticeKey",

		OldPath: P29,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Kind::NoticeKind",

		CanonicalName: "NoticeKind",

		OldPath: P29,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Kind::NoticePattern",

		CanonicalName: "NoticePattern",

		OldPath: P29,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Kind::NoticeState",

		CanonicalName: "NoticeState",

		OldPath: P29,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Kind::NoticeAuthority",

		CanonicalName: "NoticeAuthority",

		OldPath: P29,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Kind::RelationMarker",

		CanonicalName: "RelationMarker",

		OldPath: P29,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Kind::RuleFields",

		CanonicalName: "RuleFields",

		OldPath: P29,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Kind::OriginFields",

		CanonicalName: "OriginFields",

		OldPath: P29,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Kind::ContextFields",

		CanonicalName: "ContextFields",

		OldPath: P29,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Kind::LinkFields",

		CanonicalName: "LinkFields",

		OldPath: P29,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Kind::AbilityFields",

		CanonicalName: "AbilityFields",

		OldPath: P29,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Kind::ViewFields",

		CanonicalName: "ViewFields",

		OldPath: P29,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Kind::StoreFields",

		CanonicalName: "StoreFields",

		OldPath: P29,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Kind::LayoutFields",

		CanonicalName: "LayoutFields",

		OldPath: P29,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Kind::WireFields",

		CanonicalName: "WireFields",

		OldPath: P29,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Kind::ShapeFields",

		CanonicalName: "ShapeFields",

		OldPath: P29,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Kind::NoFacets",

		CanonicalName: "NoFacets",

		OldPath: P29,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Kind::Kind",

		CanonicalName: "Kind",

		OldPath: P29,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Kind::KindOf",

		CanonicalName: "KindOf",

		OldPath: P29,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Link::RelationKind",

		CanonicalName: "RelationKind",

		OldPath: P30,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Link::RelationSubject",

		CanonicalName: "RelationSubject",

		OldPath: P30,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Link",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Link::Link",

		CanonicalName: "Link",

		OldPath: P30,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Link",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Link::Edge",

		CanonicalName: "Link",

		OldPath: P30,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Link::ContainsLink",

		CanonicalName: "ContainsLink",

		OldPath: P30,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Link",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Link::PartOfLink",

		CanonicalName: "PartOfLink",

		OldPath: P30,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Link",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Measurement::ContainerUnit",

		CanonicalName: "ContainerUnit",

		OldPath: P31,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Measurement::ContainerCount",

		CanonicalName: "ContainerCount",

		OldPath: P31,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Measurement::ContainerWeight",

		CanonicalName: "ContainerWeight",

		OldPath: P31,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Measurement::ContainerDimension",

		CanonicalName: "ContainerDimension",

		OldPath: P31,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Measurement::ContainerRatio",

		CanonicalName: "ContainerRatio",

		OldPath: P31,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Measurement::ContainerQuantity",

		CanonicalName: "ContainerQuantity",

		OldPath: P31,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Measurement::ContainerRate",

		CanonicalName: "ContainerRate",

		OldPath: P31,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Measurement::ContainerScore",

		CanonicalName: "ContainerScore",

		OldPath: P31,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Measurement::ContainerRange",

		CanonicalName: "ContainerRange",

		OldPath: P31,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Measurement::ContainerDelta",

		CanonicalName: "ContainerDelta",

		OldPath: P31,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Measurement::ContainerMeasure",

		CanonicalName: "ContainerMeasure",

		OldPath: P31,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Measurement::MeasureFields",

		CanonicalName: "ContainerMeasure",

		OldPath: P31,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Placeholder::PlaceholderState",

		CanonicalName: "PlaceholderState",

		OldPath: P32,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Placeholder::PlaceholderFields",

		CanonicalName: "PlaceholderFields",

		OldPath: P32,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Placeholder",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Placeholder::PlaceholderKind",

		CanonicalName: "PlaceholderKind",

		OldPath: P32,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Container::Placeholder::Placeholder",

		CanonicalName: "Placeholder",

		OldPath: P32,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Placeholder",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Ontology::Capabilities::TypeRole",

		CanonicalName: "TypeRole",

		OldPath: P33,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Ontology::Capabilities::Capability",

		CanonicalName: "Capability",

		OldPath: P33,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Ontology::Classification::TypeFamily",

		CanonicalName: "TypeFamily",

		OldPath: P34,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Ontology::Classification::TypeCategory",

		CanonicalName: "TypeCategory",

		OldPath: P34,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Ontology::Classification::MetaType",

		CanonicalName: "MetaType",

		OldPath: P34,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Ontology::Descriptor::TypeField",

		CanonicalName: "TypeField",

		OldPath: P35,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Field",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Ontology::Descriptor::SlotDescriptor",

		CanonicalName: "SlotDescriptor",

		OldPath: P35,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Slot",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Ontology::Descriptor::FieldDescriptor",

		CanonicalName: "TypeField",

		OldPath: P35,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Mapped_RenamePropagate_Field_ModuleQualified",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Ontology::Descriptor::TypeDescriptorBody",

		CanonicalName: "TypeDescriptorRow",

		OldPath: P35,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Mapped_RenamePropagate_Container_ModuleQualified",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Ontology::Descriptor::TypeDescriptorKind",

		CanonicalName: "TypeDescriptorKind",

		OldPath: P35,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Ontology::Descriptor::TypeDescriptor",

		CanonicalName: "TypeDescriptor",

		OldPath: P35,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Ontology::Descriptor::TypeSchema",

		CanonicalName: "TypeSchema",

		OldPath: P35,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Ontology::Identity::TypeID",

		CanonicalName: "TypeID",

		OldPath: P36,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Ontology::Identity::FamilyID",

		CanonicalName: "FamilyID",

		OldPath: P36,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Ontology::Instances::TypeInstance",

		CanonicalName: "TypeInstance",

		OldPath: P37,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Instance",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Ontology::Instances::TypeSchema",

		CanonicalName: "TypeSchema",

		OldPath: P37,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Ontology::Registry::TypeRegistry",

		CanonicalName: "TypeRegistry",

		OldPath: P38,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Ontology::Relations::TypeRelation",

		CanonicalName: "TypeRelation",

		OldPath: P39,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Ontology::Relations::TypeLink",

		CanonicalName: "TypeLink",

		OldPath: P39,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Link",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Ontology::Relations::TypeGraph",

		CanonicalName: "TypeGraph",

		OldPath: P39,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Graph",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Ontology::UniversalType::UniversalTypeBody",

		CanonicalName: "UniversalTypeRow",

		OldPath: P40,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Mapped_RenamePropagate_Container_ModuleQualified",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Ontology::UniversalType::UniversalTypeKind",

		CanonicalName: "UniversalTypeKind",

		OldPath: P40,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Ontology::UniversalType::UniversalType",

		CanonicalName: "UniversalType",

		OldPath: P40,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Universal",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Ontology::Validation::OntologyValidation",

		CanonicalName: "OntologyValidation",

		OldPath: P41,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "TypeScriptProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Notice::SurfaceDescriptor",

		CanonicalName: "SurfaceDescriptor",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreSurfaceAlias",

		Dependencies: &["Notice", "SurfaceKind", "SurfaceDescriptorRow"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Notice::TypeShape",

		CanonicalName: "TypeShape",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreTypeShapeAlias",

		Dependencies: &["Notice", "TypeShapeKind", "TypeShapeRow"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Notice::Gap",

		CanonicalName: "Gap",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreSurfaceAlias",

		Dependencies: &["Notice", "GapKind", "GapRow"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Notice::Handler",

		CanonicalName: "SurfaceDescriptor",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Common::Notice::Effect",

		CanonicalName: "Effect",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreNoticeDomain_Container",

		Dependencies: &["Notice", "Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Notice::Provider",

		CanonicalName: "SurfaceDescriptor",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Common::Notice::State",

		CanonicalName: "SurfaceDescriptor",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Common::Notice::ObjectHandle",

		CanonicalName: "SurfaceDescriptor",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Common::Notice::Command",

		CanonicalName: "SurfaceDescriptor",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Common::Notice::WebviewMessage",

		CanonicalName: "SurfaceDescriptor",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Common::Notice::ExternalProtocol",

		CanonicalName: "SurfaceDescriptor",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Common::Notice::Derivation",

		CanonicalName: "SurfaceDescriptor",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Common::Notice::Local",

		CanonicalName: "SurfaceDescriptor",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Common::Notice::Process",

		CanonicalName: "Process",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreNoticeDomain_Container",

		Dependencies: &["Notice", "Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Notice::Composition",

		CanonicalName: "Composition",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreNoticeDomain_Container",

		Dependencies: &["Notice", "Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Notice::Knowledge",

		CanonicalName: "Knowledge",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreNoticeDomain_Container",

		Dependencies: &["Notice", "Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Notice::Buffer",

		CanonicalName: "SurfaceDescriptor",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Common::Notice::Catalog",

		CanonicalName: "SurfaceDescriptor",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Common::Notice::Graph",

		CanonicalName: "SurfaceDescriptor",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Common::NoticeSupport::SlotPreset",

		CanonicalName: "SlotPreset",

		OldPath: P42,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::NoticeSupport::Test::SamplePreset",

		CanonicalName: "SamplePreset",

		OldPath: P42,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Surface::Inventory::RowSlots",

		CanonicalName: "RowSlots",

		OldPath: P43,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
];
