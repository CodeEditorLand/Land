//! # Carrier::Ontology::Migration::Manifest::CarrierCore: Substrate/Carrier (Container/Carrier/Ontology core) declaration shard
//!
//! ## Contract
//!
//! - Static authored migration rows for first-party type declarations owned by
//!   Substrate/Carrier (Container/Carrier/Ontology core).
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
		ID: "Carrier::CarrierModel::EntityId",

		CanonicalName: "EntityID",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Semantic_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::CarrierModel::TypeTag",

		CanonicalName: "TypeTag",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::CarrierModel::PlaceholderId",

		CanonicalName: "PlaceholderID",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Semantic_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::CarrierModel::LinkRef",

		CanonicalName: "LinkRef",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::CarrierModel::SortKind::Enum",

		CanonicalName: "SortKind",

		NewPath: None,

		Classification: "CoreClosedModality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::CarrierModel::Sort",

		CanonicalName: "Sort",

		NewPath: None,

		Classification: "CoreSort",

		Dependencies: &["SortKind"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::CarrierModel::SchemaFields::Struct",

		CanonicalName: "SchemaFields",

		NewPath: None,

		Classification: "CoreCarrierRow",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::CarrierModel::OperationFields::Struct",

		CanonicalName: "OperationFields",

		NewPath: None,

		Classification: "CoreCarrierRow",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::CarrierModel::EffectFields::Struct",

		CanonicalName: "EffectFields",

		NewPath: None,

		Classification: "CoreCarrierRow",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::CarrierModel::ProcessFields::Struct",

		CanonicalName: "ProcessFields",

		NewPath: None,

		Classification: "CoreCarrierRow",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::CarrierModel::Atom",

		CanonicalName: "Atom",

		NewPath: None,

		Classification: "CoreAtom",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::CarrierModel::EntityKind::Enum",

		CanonicalName: "EntityKind",

		NewPath: None,

		Classification: "CoreClosedModality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::CarrierModel::ContainerRef",

		CanonicalName: "ContainerRef",

		NewPath: None,

		Classification: "CoreContainerRef",

		Dependencies: &["EntityID", "TypeTag", "Atom", "PlaceholderID"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::CarrierModel::Members",

		CanonicalName: "Members",

		NewPath: None,

		Classification: "CoreCarrier_Collection",

		Dependencies: &["Container", "LinkRow"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::CarrierModel::ContainerGraph",

		CanonicalName: "ContainerGraph",

		NewPath: None,

		Classification: "CoreCarrier_Graph",

		Dependencies: &["ContainerRef", "LinkRow", "Members"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::CarrierModel::ContainerFields::Struct",

		CanonicalName: "ContainerFields",

		NewPath: None,

		Classification: "CoreCarrierRow",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::CarrierModel::Entity",

		CanonicalName: "Entity",

		NewPath: None,

		Classification: "CoreEntity",

		Dependencies: &[
			"Nest",
			"LinkRow",
			"Facet",
			"ChannelNotice",
			"Placeholder",
			"Atom",
		],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::CarrierModel::UniverseFields::Struct",

		CanonicalName: "UniverseFields",

		NewPath: None,

		Classification: "CoreCarrierRow",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::CarrierModel::Carrier",

		CanonicalName: "Carrier",

		NewPath: None,

		Classification: "CoreCarrier_Universal",

		Dependencies: &["Sort", "SortKind"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::CarrierModel::SchemaSort",

		CanonicalName: "SchemaSort",

		NewPath: None,

		Classification: "CoreSort",

		Dependencies: &["Sort"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::CarrierModel::ValueSort",

		CanonicalName: "ValueSort",

		NewPath: None,

		Classification: "CoreSort",

		Dependencies: &["Sort"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::CarrierModel::EntitySort",

		CanonicalName: "EntitySort",

		NewPath: None,

		Classification: "CoreSort",

		Dependencies: &["Sort"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::CarrierModel::RefSort",

		CanonicalName: "RefSort",

		NewPath: None,

		Classification: "CoreSort",

		Dependencies: &["Sort"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::CarrierModel::GraphSort",

		CanonicalName: "GraphSort",

		NewPath: None,

		Classification: "CoreSort",

		Dependencies: &["Sort"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::CarrierModel::QuantitySort",

		CanonicalName: "QuantitySort",

		NewPath: None,

		Classification: "CoreSort",

		Dependencies: &["Sort"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::CarrierModel::OperationSort",

		CanonicalName: "OperationSort",

		NewPath: None,

		Classification: "CoreSort",

		Dependencies: &["Sort"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::CarrierModel::EffectSort",

		CanonicalName: "EffectSort",

		NewPath: None,

		Classification: "CoreSort",

		Dependencies: &["Sort"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::CarrierModel::ProcessSort",

		CanonicalName: "ProcessSort",

		NewPath: None,

		Classification: "CoreSort",

		Dependencies: &["Sort"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::CarrierModel::UniverseSort",

		CanonicalName: "UniverseSort",

		NewPath: None,

		Classification: "CoreSort",

		Dependencies: &["Sort"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::CarrierModel::NodeKind::Enum",

		CanonicalName: "NodeKind",

		NewPath: None,

		Classification: "CoreClosedModality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ConnectorModel::ConnectorKind::Enum",

		CanonicalName: "ConnectorKind",

		NewPath: None,

		Classification: "CoreClosedModality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ConnectorModel::ConnectorFields::Struct",

		CanonicalName: "ConnectorFields",

		NewPath: None,

		Classification: "CoreCarrierRow",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ConnectorModel::Connector",

		CanonicalName: "Connector",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ConnectorModel::ProjectionKind::Enum",

		CanonicalName: "ProjectionKind",

		NewPath: None,

		Classification: "CoreClosedModality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ConnectorModel::ProjectionFields::Struct",

		CanonicalName: "ProjectionFields",

		NewPath: None,

		Classification: "CoreCarrierRow",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ConnectorModel::Projection",

		CanonicalName: "Projection",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::NoticeStatus::Enum",

		CanonicalName: "NoticeStatus",

		NewPath: None,

		Classification: "CoreClosedModality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::NoticeId",

		CanonicalName: "NoticeID",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Semantic_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::NoticeKey",

		CanonicalName: "NoticeKey",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::NoticeKind",

		CanonicalName: "NoticeKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::NoticePattern",

		CanonicalName: "NoticePattern",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::NoticeState",

		CanonicalName: "NoticeState",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::NoticePolicy",

		CanonicalName: "RuleFields",

		NewPath: None,

		Classification: "CoreSlotAlias",

		Dependencies: &["RuleFields"],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "NoticePolicy",

			OldType: "NoticePolicy",

			NewName: "RuleFields",

			NewType: "RuleFields",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Canonical alias: the old type name resolves to the canonical owner type.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::NoticeAuthority",

		CanonicalName: "NoticeAuthority",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::Rule",

		CanonicalName: "RuleFields",

		NewPath: None,

		Classification: "CoreSlotAlias",

		Dependencies: &["RuleFields"],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "Rule",

			OldType: "Rule",

			NewName: "RuleFields",

			NewType: "RuleFields",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Canonical alias: the old type name resolves to the canonical owner type.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::Origin",

		CanonicalName: "OriginFields",

		NewPath: None,

		Classification: "CoreSlotAlias",

		Dependencies: &["OriginFields"],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "Origin",

			OldType: "Origin",

			NewName: "OriginFields",

			NewType: "OriginFields",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Canonical alias: the old type name resolves to the canonical owner type.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::Measure",

		CanonicalName: "ContainerMeasure",

		NewPath: None,

		Classification: "CoreSlotAlias",

		Dependencies: &["ContainerMeasure"],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "Measure",

			OldType: "Measure",

			NewName: "ContainerMeasure",

			NewType: "ContainerMeasure",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Kind::Measure = ContainerMeasure typed fields; MeasureFields removed in task-79; canonical alias only.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::Context",

		CanonicalName: "ContextFields",

		NewPath: None,

		Classification: "CoreSlotAlias",

		Dependencies: &["ContextFields"],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "Context",

			OldType: "Context",

			NewName: "ContextFields",

			NewType: "ContextFields",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Canonical alias: the old type name resolves to the canonical owner type.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::Ability",

		CanonicalName: "AbilityFields",

		NewPath: None,

		Classification: "CoreSlotAlias",

		Dependencies: &["AbilityFields"],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "Ability",

			OldType: "Ability",

			NewName: "AbilityFields",

			NewType: "AbilityFields",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Canonical alias: the old type name resolves to the canonical owner type.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::View",

		CanonicalName: "ViewFields",

		NewPath: None,

		Classification: "CoreSlotAlias",

		Dependencies: &["ViewFields"],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "View",

			OldType: "View",

			NewName: "ViewFields",

			NewType: "ViewFields",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Canonical alias: the old type name resolves to the canonical owner type.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::Store",

		CanonicalName: "StoreFields",

		NewPath: None,

		Classification: "CoreSlotAlias",

		Dependencies: &["StoreFields"],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "Store",

			OldType: "Store",

			NewName: "StoreFields",

			NewType: "StoreFields",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Canonical alias: the old type name resolves to the canonical owner type.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::Layout",

		CanonicalName: "LayoutFields",

		NewPath: None,

		Classification: "CoreSlotAlias",

		Dependencies: &["LayoutFields"],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "Layout",

			OldType: "Layout",

			NewName: "LayoutFields",

			NewType: "LayoutFields",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Canonical alias: the old type name resolves to the canonical owner type.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::Shape",

		CanonicalName: "ShapeFields",

		NewPath: None,

		Classification: "CoreSlotAlias",

		Dependencies: &["ShapeFields"],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "Shape",

			OldType: "Shape",

			NewName: "ShapeFields",

			NewType: "ShapeFields",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Canonical alias: the old type name resolves to the canonical owner type.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::NoticeOrigin",

		CanonicalName: "OriginFields",

		NewPath: None,

		Classification: "CoreSlotAlias",

		Dependencies: &["OriginFields"],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "NoticeOrigin",

			OldType: "NoticeOrigin",

			NewName: "OriginFields",

			NewType: "OriginFields",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Canonical alias: the old type name resolves to the canonical owner type.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::NoticeMeasure",

		CanonicalName: "ContainerMeasure",

		NewPath: None,

		Classification: "CoreSlotAlias",

		Dependencies: &["ContainerMeasure"],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "NoticeMeasure",

			OldType: "NoticeMeasure",

			NewName: "ContainerMeasure",

			NewType: "ContainerMeasure",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Kind::Measure = ContainerMeasure typed fields; MeasureFields removed in task-79; canonical alias only.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::NoticeContext",

		CanonicalName: "ContextFields",

		NewPath: None,

		Classification: "CoreSlotAlias",

		Dependencies: &["ContextFields"],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "NoticeContext",

			OldType: "NoticeContext",

			NewName: "ContextFields",

			NewType: "ContextFields",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Canonical alias: the old type name resolves to the canonical owner type.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::NoticeLink",

		CanonicalName: "LinkFields",

		NewPath: None,

		Classification: "CoreSlotAlias",

		Dependencies: &["LinkFields"],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "NoticeLink",

			OldType: "NoticeLink",

			NewName: "LinkFields",

			NewType: "LinkFields",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Canonical alias: the old type name resolves to the canonical owner type.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::NoticeAbility",

		CanonicalName: "AbilityFields",

		NewPath: None,

		Classification: "CoreSlotAlias",

		Dependencies: &["AbilityFields"],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "NoticeAbility",

			OldType: "NoticeAbility",

			NewName: "AbilityFields",

			NewType: "AbilityFields",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Canonical alias: the old type name resolves to the canonical owner type.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::NoticeView",

		CanonicalName: "ViewFields",

		NewPath: None,

		Classification: "CoreSlotAlias",

		Dependencies: &["ViewFields"],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "NoticeView",

			OldType: "NoticeView",

			NewName: "ViewFields",

			NewType: "ViewFields",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Canonical alias: the old type name resolves to the canonical owner type.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::NoticeStore",

		CanonicalName: "StoreFields",

		NewPath: None,

		Classification: "CoreSlotAlias",

		Dependencies: &["StoreFields"],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "NoticeStore",

			OldType: "NoticeStore",

			NewName: "StoreFields",

			NewType: "StoreFields",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Canonical alias: the old type name resolves to the canonical owner type.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::NoticeLayout",

		CanonicalName: "LayoutFields",

		NewPath: None,

		Classification: "CoreSlotAlias",

		Dependencies: &["LayoutFields"],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "NoticeLayout",

			OldType: "NoticeLayout",

			NewName: "LayoutFields",

			NewType: "LayoutFields",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Canonical alias: the old type name resolves to the canonical owner type.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::NoticeWire",

		CanonicalName: "WireFields",

		NewPath: None,

		Classification: "CoreSlotAlias",

		Dependencies: &["WireFields"],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "NoticeWire",

			OldType: "NoticeWire",

			NewName: "WireFields",

			NewType: "WireFields",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Canonical alias: the old type name resolves to the canonical owner type.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::NoticeShape",

		CanonicalName: "ShapeFields",

		NewPath: None,

		Classification: "CoreSlotAlias",

		Dependencies: &["ShapeFields"],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "NoticeShape",

			OldType: "NoticeShape",

			NewName: "ShapeFields",

			NewType: "ShapeFields",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Canonical alias: the old type name resolves to the canonical owner type.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::NoticeSubject",

		CanonicalName: "NoticeSubject",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::ChannelKind::Enum",

		CanonicalName: "ChannelKind",

		NewPath: None,

		Classification: "CoreClosedModality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::Channel",

		CanonicalName: "Channel",

		NewPath: None,

		Classification: "CoreChannel",

		Dependencies: &[
			"ChannelKind",
			"NoticeChannelRoute",
			"NoticeChannelDelivery",
		],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::NoticeChannelRoute",

		CanonicalName: "NoticeChannelRoute",

		NewPath: None,

		Classification: "CoreChannel",

		Dependencies: &["Channel"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::NoticeChannelDelivery",

		CanonicalName: "NoticeChannelDelivery",

		NewPath: None,

		Classification: "CoreChannel",

		Dependencies: &["Channel"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::NoticeFacet::Enum",

		CanonicalName: "NoticeFacet",

		NewPath: None,

		Classification: "CoreClosedModality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::FacetRow::Struct",

		CanonicalName: "FacetRow",

		NewPath: None,

		Classification: "CoreCarrierRow",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::NoFacets",

		CanonicalName: "NoFacets",

		NewPath: None,

		Classification: "CoreCarrier_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::Facets",

		CanonicalName: "Facets",

		NewPath: None,

		Classification: "CoreFacets",

		Dependencies: &["Facet", "NoticeFacet"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::Kind",

		CanonicalName: "Kind",

		NewPath: None,

		Classification: "CoreKind",

		Dependencies: &["Container"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::Container",

		CanonicalName: "Container",

		NewPath: None,

		Classification: "CoreContainer",

		Dependencies: &["Kind", "NoticeID", "NoticeStatus"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::FunctionalityModel::FunctionalityFamily::Enum",

		CanonicalName: "FunctionalityFamily",

		NewPath: None,

		Classification: "CoreClosedModality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::FunctionalityModel::FunctionalityPrimitive::Enum",

		CanonicalName: "FunctionalityPrimitive",

		NewPath: None,

		Classification: "CoreClosedModality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::FunctionalityModel::FunctionalityPlane::Enum",

		CanonicalName: "FunctionalityPlane",

		NewPath: None,

		Classification: "CoreClosedModality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::FunctionalityModel::FunctionalityGeneration::Enum",

		CanonicalName: "FunctionalityGeneration",

		NewPath: None,

		Classification: "CoreClosedModality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::FunctionalityModel::FunctionalityFields::Struct",

		CanonicalName: "FunctionalityFields",

		NewPath: None,

		Classification: "CoreCarrierRow",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::FunctionalityModel::Functionality",

		CanonicalName: "Functionality",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::FunctionalityModel::FunctionalityRow",

		CanonicalName: "FunctionalityRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::FunctionalityModel::FunctionalityRegistryRow::Struct",

		CanonicalName: "FunctionalityRegistryRow",

		NewPath: None,

		Classification: "CoreCarrierRow",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::FunctionalityModel::FunctionalityRegistry",

		CanonicalName: "FunctionalityRegistry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::FunctionalityModel::FunctionalitySeed",

		CanonicalName: "FunctionalitySeed",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::LawModel::LawFamily::Enum",

		CanonicalName: "LawFamily",

		NewPath: None,

		Classification: "CoreClosedModality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::LawModel::LawKind::Enum",

		CanonicalName: "LawKind",

		NewPath: None,

		Classification: "CoreClosedModality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::LawModel::LawFields::Struct",

		CanonicalName: "LawFields",

		NewPath: None,

		Classification: "CoreCarrierRow",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::LawModel::LawRow",

		CanonicalName: "LawRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::LawModel::LawViolation",

		CanonicalName: "LawViolation",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::MeasureModel::ContainerUnit",

		CanonicalName: "ContainerUnit",

		NewPath: None,

		Classification: "CoreMeasure_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::MeasureModel::ContainerCount",

		CanonicalName: "ContainerCount",

		NewPath: None,

		Classification: "CoreMeasure_Atom",

		Dependencies: &["ContainerUnit"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::MeasureModel::ContainerWeight",

		CanonicalName: "ContainerWeight",

		NewPath: None,

		Classification: "CoreMeasure_Atom",

		Dependencies: &["ContainerUnit"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::MeasureModel::ContainerRatio",

		CanonicalName: "ContainerRatio",

		NewPath: None,

		Classification: "CoreMeasure_Atom",

		Dependencies: &["ContainerCount"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::MeasureModel::ContainerDimension::Enum",

		CanonicalName: "ContainerDimension",

		NewPath: None,

		Classification: "CoreClosedModality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::MeasureModel::QuantityDimension",

		CanonicalName: "QuantityDimension",

		NewPath: None,

		Classification: "CoreMeasure_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::MeasureModel::ContainerQuantity",

		CanonicalName: "ContainerQuantity",

		NewPath: None,

		Classification: "CoreMeasure_Atom",

		Dependencies: &["ContainerUnit", "QuantityDimension"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::MeasureModel::ContainerRange",

		CanonicalName: "ContainerRange",

		NewPath: None,

		Classification: "CoreMeasure_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::MeasureModel::ContainerDelta",

		CanonicalName: "ContainerDelta",

		NewPath: None,

		Classification: "CoreMeasure_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::MeasureModel::ContainerRate",

		CanonicalName: "ContainerRate",

		NewPath: None,

		Classification: "CoreMeasure_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::MeasureModel::ContainerScore",

		CanonicalName: "ContainerScore",

		NewPath: None,

		Classification: "CoreMeasure_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::MeasureModel::ContainerMeasure",

		CanonicalName: "ContainerMeasure",

		NewPath: None,

		Classification: "CoreMeasure_Container",

		Dependencies: &[
			"ContainerUnit",
			"ContainerCount",
			"ContainerWeight",
			"ContainerRatio",
		],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::MeasureModel::ContainerSample",

		CanonicalName: "ContainerSample",

		NewPath: None,

		Classification: "CoreMeasure_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::MeasureModel::ContainerSeries",

		CanonicalName: "ContainerSeries",

		NewPath: None,

		Classification: "CoreMeasure_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::MeasureModel::ContainerHistogram",

		CanonicalName: "ContainerHistogram",

		NewPath: None,

		Classification: "CoreMeasure_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::MeasureRowModel::ContainerMeasureErrorKind::Enum",

		CanonicalName: "ContainerMeasureErrorKind",

		NewPath: None,

		Classification: "CoreClosedModality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::MeasureRowModel::ContainerMeasureError",

		CanonicalName: "ContainerMeasureError",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::Capabilities::Capability::Enum",

		CanonicalName: "Capability",

		NewPath: None,

		Classification: "CoreClosedModality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::Capabilities::CapabilityProfile::Struct",

		CanonicalName: "CapabilityProfile",

		NewPath: None,

		Classification: "CoreCarrierRow",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::Classification::MetaType::Enum",

		CanonicalName: "MetaType",

		NewPath: None,

		Classification: "CoreClosedModality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::Classification::TypeFamily::Enum",

		CanonicalName: "TypeFamily",

		NewPath: None,

		Classification: "CoreClosedModality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::Classification::TypeCategory::Enum",

		CanonicalName: "TypeCategory",

		NewPath: None,

		Classification: "CoreClosedModality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::Classification::TypeRole::Enum",

		CanonicalName: "TypeRole",

		NewPath: None,

		Classification: "CoreClosedModality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::Descriptor::Slot::Enum",

		CanonicalName: "Slot",

		NewPath: None,

		Classification: "CoreClosedModality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::Descriptor::TypeField",

		CanonicalName: "TypeField",

		NewPath: None,

		Classification: "CoreOntology_Field",

		Dependencies: &["TypeID", "TypeRole", "NoticeFacet"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::Descriptor::FieldDescriptor",

		CanonicalName: "TypeField",

		NewPath: None,

		Classification: "CoreOntologyAlias_Field",

		Dependencies: &["TypeField"],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "FieldDescriptor",

			OldType: "FieldDescriptor",

			NewName: "TypeField",

			NewType: "TypeField",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Canonical alias: the old type name resolves to the canonical owner type.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::Descriptor::SlotDescriptor",

		CanonicalName: "SlotDescriptor",

		NewPath: None,

		Classification: "CoreOntology_Slot",

		Dependencies: &["Slot", "TypeID", "NoticeFacet"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::Descriptor::TypeDescriptorRow::Struct",

		CanonicalName: "TypeDescriptorRow",

		NewPath: None,

		Classification: "CoreCarrierRow",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::Descriptor::TypeDescriptorKind",

		CanonicalName: "TypeDescriptorKind",

		NewPath: None,

		Classification: "CoreOntology_Schema",

		Dependencies: &["Kind", "TypeDescriptorRow"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::Descriptor::TypeDescriptor",

		CanonicalName: "TypeDescriptor",

		NewPath: None,

		Classification: "CoreOntology_Container",

		Dependencies: &[
			"Container",
			"TypeDescriptorKind",
			"TypeDescriptorRow",
			"TypeField",
			"TypeRelationRow",
			"Facet",
		],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "TypeDescriptor",

			OldType: "Container<TypeDescriptorKind>",

			NewName: "TypeDescriptor",

			NewType: "Container<TypeDescriptorKind>",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "TypeDescriptor is a Container row; Body TypeDescriptorRow::Struct carries typed Fields/Slots/Relations/Facets.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::Identity::TypeID",

		CanonicalName: "TypeID",

		NewPath: None,

		Classification: "CoreOntology_Semantic",

		Dependencies: &["NoticeID"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::Identity::FamilyID",

		CanonicalName: "FamilyID",

		NewPath: None,

		Classification: "CoreOntology_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::Identity::TypeName",

		CanonicalName: "TypeName",

		NewPath: None,

		Classification: "CoreOntology_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::Instances::TypeInstance",

		CanonicalName: "TypeInstance",

		NewPath: None,

		Classification: "CoreOntology_Instance",

		Dependencies: &["Container", "TypeSchema"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::Instances::TypeInstanceID",

		CanonicalName: "TypeID",

		NewPath: None,

		Classification: "CoreOntologyAlias_Semantic",

		Dependencies: &["TypeID"],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "TypeInstanceID",

			OldType: "TypeInstanceID",

			NewName: "TypeID",

			NewType: "TypeID",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Canonical alias: the old type name resolves to the canonical owner type.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::Migration::Classification::ClassificationID",

		CanonicalName: "ClassificationID",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::Migration::Classification::MigrationClassification::Struct",

		CanonicalName: "MigrationClassification",

		NewPath: None,

		Classification: "CoreCarrierRow",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::Migration::Compatibility::CompatibilityRequirement::Enum",

		CanonicalName: "CompatibilityRequirement",

		NewPath: None,

		Classification: "CoreClosedModality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::Migration::Entry::DeclarationKind::Enum",

		CanonicalName: "DeclarationKind",

		NewPath: None,

		Classification: "CoreClosedModality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::Migration::Entry::DeclarationOrigin::Enum",

		CanonicalName: "DeclarationOrigin",

		NewPath: None,

		Classification: "CoreClosedModality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::Migration::Entry::FieldChange::Enum",

		CanonicalName: "FieldChange",

		NewPath: None,

		Classification: "CoreClosedModality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::Migration::Entry::FieldTransitionRow::Struct",

		CanonicalName: "FieldTransitionRow",

		NewPath: None,

		Classification: "CoreCarrierRow",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::Migration::Entry::MigrationEntry::Struct",

		CanonicalName: "MigrationEntry",

		NewPath: None,

		Classification: "Removed_CarrierBody",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::Migration::Entry::MigrationEntryRow::Struct",

		CanonicalName: "MigrationEntryRow",

		NewPath: None,

		Classification: "CoreCarrierRow",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::Migration::Manifest::ShardRow::Struct",

		CanonicalName: "ShardRow",

		NewPath: None,

		Classification: "CoreCarrierRow",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::Migration::Modules::ModuleFileRow::Struct",

		CanonicalName: "ModuleFileRow",

		NewPath: None,

		Classification: "Removed_CarrierBody",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::Migration::Modules::ModuleShardRow::Struct",

		CanonicalName: "ModuleShardRow",

		NewPath: None,

		Classification: "Removed_CarrierBody",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::Migration::Registry::MigrationSummary::Struct",

		CanonicalName: "MigrationSummary",

		NewPath: None,

		Classification: "CoreCarrierRow",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::Migration::Registry::MigrationRegistry::Struct",

		CanonicalName: "MigrationRegistry",

		NewPath: None,

		Classification: "CoreCarrierRow",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::Migration::Status::MigrationStatus::Enum",

		CanonicalName: "MigrationStatus",

		NewPath: None,

		Classification: "CoreClosedModality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::Registry::TypeRegistryRow::Struct",

		CanonicalName: "TypeRegistryRow",

		NewPath: None,

		Classification: "CoreCarrierRow",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::Registry::TypeRegistryKind",

		CanonicalName: "TypeRegistryKind",

		NewPath: None,

		Classification: "CoreOntology_Schema",

		Dependencies: &["Kind", "TypeRegistryRow"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::Registry::TypeRegistry",

		CanonicalName: "TypeRegistry",

		NewPath: None,

		Classification: "CoreOntology_Registry",

		Dependencies: &[
			"Container",
			"TypeRegistryKind",
			"TypeDescriptor",
			"TypeGraph",
		],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::Registry::TypeGraphRow::Struct",

		CanonicalName: "TypeGraphRow",

		NewPath: None,

		Classification: "CoreCarrierRow",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::Registry::TypeGraphKind",

		CanonicalName: "TypeGraphKind",

		NewPath: None,

		Classification: "CoreOntology_Schema",

		Dependencies: &["Kind", "TypeGraphRow"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::Registry::TypeGraph",

		CanonicalName: "TypeGraph",

		NewPath: None,

		Classification: "CoreOntology_Graph",

		Dependencies: &[
			"Container",
			"TypeGraphKind",
			"TypeDescriptor",
			"TypeRelationRow",
		],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::Relations::TypeRelationRow::Struct",

		CanonicalName: "TypeRelationRow",

		NewPath: None,

		Classification: "CoreCarrierRow",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::Relations::TypeLink",

		CanonicalName: "TypeLink",

		NewPath: None,

		Classification: "CoreOntology_Link",

		Dependencies: &["Link", "RelationKind"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::Relations::TypeEdge",

		CanonicalName: "TypeLink",

		NewPath: None,

		Classification: "CoreOntologyAlias_Link",

		Dependencies: &["TypeLink"],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "TypeEdge",

			OldType: "TypeEdge",

			NewName: "TypeLink",

			NewType: "TypeLink",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Canonical alias: the old type name resolves to the canonical owner type.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::Relations::TypeLinkRow",

		CanonicalName: "RelationRow",

		NewPath: None,

		Classification: "CoreOntologyAlias_Container",

		Dependencies: &["RelationRow"],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "TypeLinkRow",

			OldType: "TypeLinkRow",

			NewName: "RelationRow",

			NewType: "RelationRow",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Canonical alias: the old type name resolves to the canonical owner type.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::UniversalType::UniversalTypeRow::Struct",

		CanonicalName: "UniversalTypeRow",

		NewPath: None,

		Classification: "CoreCarrierRow",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::UniversalType::UniversalTypeKind",

		CanonicalName: "UniversalTypeKind",

		NewPath: None,

		Classification: "CoreOntology_Schema",

		Dependencies: &["Kind", "UniversalTypeRow"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::UniversalType::UniversalType",

		CanonicalName: "UniversalType",

		NewPath: None,

		Classification: "CoreOntology_Universal",

		Dependencies: &["Container", "UniversalTypeKind", "TypeDescriptor"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::PlaceholderModel::PlaceholderState::Enum",

		CanonicalName: "PlaceholderState",

		NewPath: None,

		Classification: "CoreClosedModality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::PlaceholderModel::PlaceholderFields::Struct",

		CanonicalName: "PlaceholderFields",

		NewPath: None,

		Classification: "CoreCarrierRow",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::PlaceholderModel::PlaceholderKind",

		CanonicalName: "PlaceholderKind",

		NewPath: None,

		Classification: "CorePlaceholder",

		Dependencies: &["Kind"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::RelationModel::RelationKind::Enum",

		CanonicalName: "RelationKind",

		NewPath: None,

		Classification: "CoreClosedModality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::RelationModel::Relation",

		CanonicalName: "Relation",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Relation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::RelationModel::RelationRow::Struct",

		CanonicalName: "RelationRow",

		NewPath: None,

		Classification: "CoreCarrierRow",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::RelationModel::LinkRow",

		CanonicalName: "RelationRow",

		NewPath: None,

		Classification: "CoreRelationAlias",

		Dependencies: &["RelationRow"],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "LinkRow",

			OldType: "LinkRow",

			NewName: "RelationRow",

			NewType: "RelationRow",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Canonical alias: the old type name resolves to the canonical owner type.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Carrier::RelationModel::RelationSubject",

		CanonicalName: "RelationSubject",

		NewPath: None,

		Classification: "CoreRelationSubject",

		Dependencies: &["Kind", "RelationKind"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::RowHelperModel::ContainerRow",

		CanonicalName: "ContainerRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::SchemaModel::MeasurementRowFields::Struct",

		CanonicalName: "MeasurementRowFields",

		NewPath: None,

		Classification: "CoreCarrierRow",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::SchemaModel::InstrumentRowFields::Struct",

		CanonicalName: "InstrumentRowFields",

		NewPath: None,

		Classification: "CoreCarrierRow",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::SchemaModel::OperationRowFields::Struct",

		CanonicalName: "OperationRowFields",

		NewPath: None,

		Classification: "CoreCarrierRow",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::SchemaModel::BoundaryRowFields::Struct",

		CanonicalName: "BoundaryRowFields",

		NewPath: None,

		Classification: "CoreCarrierRow",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::SchemaModel::RuntimeRowFields::Struct",

		CanonicalName: "RuntimeRowFields",

		NewPath: None,

		Classification: "CoreCarrierRow",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::SchemaModel::CollectionRowFields::Struct",

		CanonicalName: "CollectionRowFields",

		NewPath: None,

		Classification: "CoreCarrierRow",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::SchemaModel::NestKind",

		CanonicalName: "NestKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::SchemaModel::UniverseKind",

		CanonicalName: "UniverseKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::SchemaModel::PlaceholderRow",

		CanonicalName: "PlaceholderRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::TermModel::TermEffect::Struct",

		CanonicalName: "TermEffect",

		NewPath: None,

		Classification: "CoreCarrierRow",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::TermModel::TermRewrite::Struct",

		CanonicalName: "TermRewrite",

		NewPath: None,

		Classification: "CoreCarrierRow",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::TermModel::TermProof::Struct",

		CanonicalName: "TermProof",

		NewPath: None,

		Classification: "CoreCarrierRow",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::TermModel::Term",

		CanonicalName: "Term",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::TermModel::Algebra",

		CanonicalName: "Algebra",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::TermModel::Morphism",

		CanonicalName: "Morphism",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::TermModel::IdentityMorphism",

		CanonicalName: "IdentityMorphism",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::CarrierModel::Children",

		CanonicalName: "Members",

		NewPath: None,

		Classification: "CoreCarrier_Collection",

		Dependencies: &["Members"],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "Children",

			OldType: "Children",

			NewName: "Members",

			NewType: "Members",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Canonical alias: the old type name resolves to the canonical owner type.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Carrier::CarrierModel::ContainerBody",

		CanonicalName: "ContainerFields",

		NewPath: None,

		Classification: "CoreContainerBodyAlias",

		Dependencies: &["ContainerFields"],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "ContainerBody",

			OldType: "ContainerBody",

			NewName: "ContainerFields",

			NewType: "ContainerFields",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Canonical alias: the old type name resolves to the canonical owner type.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Carrier::CarrierModel::Nest",

		CanonicalName: "Nest",

		NewPath: None,

		Classification: "CoreContainerAlias",

		Dependencies: &["Container", "ContainerKind"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::CarrierModel::Universe",

		CanonicalName: "Universe",

		NewPath: None,

		Classification: "CoreCarrier_Universal",

		Dependencies: &["Container", "UniverseFields"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::CarrierModel::EntityCarrier",

		CanonicalName: "EntityCarrier",

		NewPath: None,

		Classification: "CoreCarrier_Entity",

		Dependencies: &["Carrier", "EntitySort", "Entity"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::ChannelNotice",

		CanonicalName: "ChannelNotice",

		NewPath: None,

		Classification: "CoreChannel",

		Dependencies: &["Channel", "ChannelSubject"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::ChannelKindValue",

		CanonicalName: "ChannelKind",

		NewPath: None,

		Classification: "CoreClosedAlias",

		Dependencies: &["ChannelKind"],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "ChannelKindValue",

			OldType: "ChannelKindValue",

			NewName: "ChannelKind",

			NewType: "ChannelKind",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Canonical alias: the old type name resolves to the canonical owner type.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::ChannelKindType",

		CanonicalName: "ChannelKind",

		NewPath: None,

		Classification: "CoreClosedAlias",

		Dependencies: &["ChannelKind"],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "ChannelKindType",

			OldType: "ChannelKindType",

			NewName: "ChannelKind",

			NewType: "ChannelKind",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Canonical alias: the old type name resolves to the canonical owner type.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::ChannelId",

		CanonicalName: "ChannelID",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Semantic_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::ChannelKey",

		CanonicalName: "ChannelKey",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::Route",

		CanonicalName: "Route",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::Table",

		CanonicalName: "Table",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::Dispatch",

		CanonicalName: "Dispatch",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::Policy",

		CanonicalName: "Policy",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::Filter",

		CanonicalName: "Filter",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::Subscriber",

		CanonicalName: "Subscriber",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::Direction",

		CanonicalName: "Direction",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::Scope",

		CanonicalName: "Scope",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::Correlation",

		CanonicalName: "Correlation",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::Sequence",

		CanonicalName: "Sequence",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::Retention",

		CanonicalName: "Retention",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::Backpressure",

		CanonicalName: "Backpressure",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::Ack",

		CanonicalName: "Ack",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::Reply",

		CanonicalName: "Reply",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::Wire",

		CanonicalName: "Wire",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::Codec",

		CanonicalName: "Codec",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::Event",

		CanonicalName: "Event",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::Message",

		CanonicalName: "Message",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::NoticeChannel",

		CanonicalName: "Channel",

		NewPath: None,

		Classification: "CoreChannelAlias",

		Dependencies: &["Channel"],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "NoticeChannel",

			OldType: "NoticeChannel",

			NewName: "Channel",

			NewType: "Channel",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Canonical alias: the old type name resolves to the canonical owner type.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::IdentityFacet",

		CanonicalName: "Facet",

		NewPath: None,

		Classification: "CoreFacetAlias",

		Dependencies: &["Facet"],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "IdentityFacet",

			OldType: "IdentityFacet",

			NewName: "Facet",

			NewType: "Facet",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Canonical alias: the old type name resolves to the canonical owner type.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::FacetsFacet",

		CanonicalName: "Facet",

		NewPath: None,

		Classification: "CoreFacetAlias",

		Dependencies: &["Facet"],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "FacetsFacet",

			OldType: "FacetsFacet",

			NewName: "Facet",

			NewType: "Facet",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Canonical alias: the old type name resolves to the canonical owner type.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::MetadataFacet",

		CanonicalName: "Facet",

		NewPath: None,

		Classification: "CoreFacetAlias",

		Dependencies: &["Facet"],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "MetadataFacet",

			OldType: "MetadataFacet",

			NewName: "Facet",

			NewType: "Facet",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Canonical alias: the old type name resolves to the canonical owner type.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::LifecycleFacet",

		CanonicalName: "Facet",

		NewPath: None,

		Classification: "CoreFacetAlias",

		Dependencies: &["Facet"],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "LifecycleFacet",

			OldType: "LifecycleFacet",

			NewName: "Facet",

			NewType: "Facet",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Canonical alias: the old type name resolves to the canonical owner type.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::ObservationFacet",

		CanonicalName: "Facet",

		NewPath: None,

		Classification: "CoreFacetAlias",

		Dependencies: &["Facet"],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "ObservationFacet",

			OldType: "ObservationFacet",

			NewName: "Facet",

			NewType: "Facet",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Canonical alias: the old type name resolves to the canonical owner type.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::SecurityFacet",

		CanonicalName: "Facet",

		NewPath: None,

		Classification: "CoreFacetAlias",

		Dependencies: &["Facet"],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "SecurityFacet",

			OldType: "SecurityFacet",

			NewName: "Facet",

			NewType: "Facet",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Canonical alias: the old type name resolves to the canonical owner type.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::VersionFacet",

		CanonicalName: "Facet",

		NewPath: None,

		Classification: "CoreFacetAlias",

		Dependencies: &["Facet"],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "VersionFacet",

			OldType: "VersionFacet",

			NewName: "Facet",

			NewType: "Facet",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Canonical alias: the old type name resolves to the canonical owner type.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::PresentationFacet",

		CanonicalName: "Facet",

		NewPath: None,

		Classification: "CoreFacetAlias",

		Dependencies: &["Facet"],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "PresentationFacet",

			OldType: "PresentationFacet",

			NewName: "Facet",

			NewType: "Facet",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Canonical alias: the old type name resolves to the canonical owner type.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::TestEvidenceFacet",

		CanonicalName: "Facet",

		NewPath: None,

		Classification: "CoreFacetAlias",

		Dependencies: &["Facet"],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "TestEvidenceFacet",

			OldType: "TestEvidenceFacet",

			NewName: "Facet",

			NewType: "Facet",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Canonical alias: the old type name resolves to the canonical owner type.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::DeliveryFacet",

		CanonicalName: "Facet",

		NewPath: None,

		Classification: "CoreFacetAlias",

		Dependencies: &["Facet"],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "DeliveryFacet",

			OldType: "DeliveryFacet",

			NewName: "Facet",

			NewType: "Facet",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Canonical alias: the old type name resolves to the canonical owner type.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::ProcessFacet",

		CanonicalName: "Facet",

		NewPath: None,

		Classification: "CoreFacetAlias",

		Dependencies: &["Facet"],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "ProcessFacet",

			OldType: "ProcessFacet",

			NewName: "Facet",

			NewType: "Facet",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Canonical alias: the old type name resolves to the canonical owner type.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::CompositionFacet",

		CanonicalName: "Facet",

		NewPath: None,

		Classification: "CoreFacetAlias",

		Dependencies: &["Facet"],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "CompositionFacet",

			OldType: "CompositionFacet",

			NewName: "Facet",

			NewType: "Facet",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Canonical alias: the old type name resolves to the canonical owner type.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::KnowledgeFacet",

		CanonicalName: "Facet",

		NewPath: None,

		Classification: "CoreFacetAlias",

		Dependencies: &["Facet"],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "KnowledgeFacet",

			OldType: "KnowledgeFacet",

			NewName: "Facet",

			NewType: "Facet",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Canonical alias: the old type name resolves to the canonical owner type.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::BufferFacet",

		CanonicalName: "Facet",

		NewPath: None,

		Classification: "CoreFacetAlias",

		Dependencies: &["Facet"],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "BufferFacet",

			OldType: "BufferFacet",

			NewName: "Facet",

			NewType: "Facet",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Canonical alias: the old type name resolves to the canonical owner type.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::CompatibilityFacet",

		CanonicalName: "Facet",

		NewPath: None,

		Classification: "CoreFacetAlias",

		Dependencies: &["Facet"],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "CompatibilityFacet",

			OldType: "CompatibilityFacet",

			NewName: "Facet",

			NewType: "Facet",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Canonical alias: the old type name resolves to the canonical owner type.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::PerformanceFacet",

		CanonicalName: "Facet",

		NewPath: None,

		Classification: "CoreFacetAlias",

		Dependencies: &["Facet"],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "PerformanceFacet",

			OldType: "PerformanceFacet",

			NewName: "Facet",

			NewType: "Facet",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Canonical alias: the old type name resolves to the canonical owner type.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::LocalizationFacet",

		CanonicalName: "Facet",

		NewPath: None,

		Classification: "CoreFacetAlias",

		Dependencies: &["Facet"],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "LocalizationFacet",

			OldType: "LocalizationFacet",

			NewName: "Facet",

			NewType: "Facet",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Canonical alias: the old type name resolves to the canonical owner type.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::EnvironmentFacet",

		CanonicalName: "Facet",

		NewPath: None,

		Classification: "CoreFacetAlias",

		Dependencies: &["Facet"],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "EnvironmentFacet",

			OldType: "EnvironmentFacet",

			NewName: "Facet",

			NewType: "Facet",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Canonical alias: the old type name resolves to the canonical owner type.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::SessionFacet",

		CanonicalName: "Facet",

		NewPath: None,

		Classification: "CoreFacetAlias",

		Dependencies: &["Facet"],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "SessionFacet",

			OldType: "SessionFacet",

			NewName: "Facet",

			NewType: "Facet",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Canonical alias: the old type name resolves to the canonical owner type.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::AuditFacet",

		CanonicalName: "Facet",

		NewPath: None,

		Classification: "CoreFacetAlias",

		Dependencies: &["Facet"],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "AuditFacet",

			OldType: "AuditFacet",

			NewName: "Facet",

			NewType: "Facet",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Canonical alias: the old type name resolves to the canonical owner type.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::FeatureFacet",

		CanonicalName: "Facet",

		NewPath: None,

		Classification: "CoreFacetAlias",

		Dependencies: &["Facet"],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "FeatureFacet",

			OldType: "FeatureFacet",

			NewName: "Facet",

			NewType: "Facet",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Canonical alias: the old type name resolves to the canonical owner type.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::ConflictFacet",

		CanonicalName: "Facet",

		NewPath: None,

		Classification: "CoreFacetAlias",

		Dependencies: &["Facet"],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "ConflictFacet",

			OldType: "ConflictFacet",

			NewName: "Facet",

			NewType: "Facet",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Canonical alias: the old type name resolves to the canonical owner type.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::DiagnosticsFacet",

		CanonicalName: "Facet",

		NewPath: None,

		Classification: "CoreFacetAlias",

		Dependencies: &["Facet"],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "DiagnosticsFacet",

			OldType: "DiagnosticsFacet",

			NewName: "Facet",

			NewType: "Facet",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Canonical alias: the old type name resolves to the canonical owner type.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::ExtensionFacet",

		CanonicalName: "Facet",

		NewPath: None,

		Classification: "CoreFacetAlias",

		Dependencies: &["Facet"],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "ExtensionFacet",

			OldType: "ExtensionFacet",

			NewName: "Facet",

			NewType: "Facet",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Canonical alias: the old type name resolves to the canonical owner type.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::IdentityAccessFacet",

		CanonicalName: "Facet",

		NewPath: None,

		Classification: "CoreFacetAlias",

		Dependencies: &["Facet"],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "IdentityAccessFacet",

			OldType: "IdentityAccessFacet",

			NewName: "Facet",

			NewType: "Facet",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Canonical alias: the old type name resolves to the canonical owner type.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::NoticeFacets",

		CanonicalName: "Facets",

		NewPath: None,

		Classification: "CoreFacetsAlias",

		Dependencies: &["Facets"],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "NoticeFacets",

			OldType: "NoticeFacets",

			NewName: "Facets",

			NewType: "Facets",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Canonical alias: the old type name resolves to the canonical owner type.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::Facet",

		CanonicalName: "Facet",

		NewPath: None,

		Classification: "CoreFacet",

		Dependencies: &["Container", "FacetKind", "FacetRow"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::FacetCollection",

		CanonicalName: "Facets",

		NewPath: None,

		Classification: "CoreFacetsAlias",

		Dependencies: &["Facets"],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "FacetCollection",

			OldType: "FacetCollection",

			NewName: "Facets",

			NewType: "Facets",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Canonical alias: the old type name resolves to the canonical owner type.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Carrier::ContainerSchema::Row",

		CanonicalName: "Container",

		NewPath: None,

		Classification: "CoreContainerAlias",

		Dependencies: &["Container"],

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
		ID: "Carrier::ContainerSchema::Notice",

		CanonicalName: "Container",

		NewPath: None,

		Classification: "CoreNoticeAlias",

		Dependencies: &["Container", "Kind"],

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
		ID: "Carrier::ContainerSchema::Item",

		CanonicalName: "Container",

		NewPath: None,

		Classification: "CoreContainerAlias",

		Dependencies: &["Container"],

		Fields: &[FieldTransitionRow::Struct {
			OldName: "Item",

			OldType: "Item",

			NewName: "Container",

			NewType: "Container",

			Change: FieldChange::Enum::AliasTarget,

			Rationale: "Canonical alias: the old type name resolves to the canonical owner type.",
		}],
	},
	CuratedEntry::Struct {
		ID: "Carrier::MeasureModel::ContainerSpan",

		CanonicalName: "ContainerSpan",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::MeasureModel::ContainerWindow",

		CanonicalName: "ContainerWindow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::MeasureModel::ContainerDiff",

		CanonicalName: "ContainerDiff",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::MeasureModel::ContainerChangeSet",

		CanonicalName: "ContainerChangeSet",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::MeasureModel::ContainerDistribution",

		CanonicalName: "ContainerDistribution",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::PlaceholderModel::Placeholder",

		CanonicalName: "Placeholder",

		NewPath: None,

		Classification: "CorePlaceholder",

		Dependencies: &["Container", "PlaceholderState", "PlaceholderFields"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::RelationModel::Link",

		CanonicalName: "Link",

		NewPath: None,

		Classification: "CoreLink",

		Dependencies: &["Container", "RelationSubject"],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::RelationModel::Edge",

		CanonicalName: "Link",

		NewPath: None,

		Classification: "CoreLinkAlias",

		Dependencies: &["Link"],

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
		ID: "Carrier::RelationModel::ContainsLink",

		CanonicalName: "ContainsLink",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Link",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::RelationModel::PartOfLink",

		CanonicalName: "PartOfLink",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Link",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::AlembicModel::AlembicFlowFields::Struct",

		CanonicalName: "Struct",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::AlembicModel::AlembicFlow",

		CanonicalName: "AlembicFlow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::AlembicModel::AlembicRegisterRow::Struct",

		CanonicalName: "Struct",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::AlembicModel::AlembicRegister",

		CanonicalName: "AlembicRegister",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::AlembicModel::AlembicBenchmark",

		CanonicalName: "AlembicBenchmark",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::AlembicModel::AlembicBenchmarkReportRow::Struct",

		CanonicalName: "Struct",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::AlembicModel::AlembicBenchmarkReport",

		CanonicalName: "AlembicBenchmarkReport",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::AlembicModel::AlembicSeedRow",

		CanonicalName: "AlembicSeedRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::Framework::FrameworkDescriptorRow::Struct",

		CanonicalName: "Struct",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::Framework::FrameworkDescriptorKind",

		CanonicalName: "FrameworkDescriptorKind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::Framework::FrameworkDescriptor",

		CanonicalName: "FrameworkDescriptor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::KindSeed::KindMarkerRow::Struct",

		CanonicalName: "Struct",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::Migration::Rename::PropagationMapFields::Struct",

		CanonicalName: "Struct",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::Migration::Rename::PropagationMap",

		CanonicalName: "PropagationMap",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::Migration::Rename::PinUpstreamFields::Struct",

		CanonicalName: "Struct",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::Migration::Rename::PinUpstream",

		CanonicalName: "PinUpstream",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::Migration::Rename::RenameBatchFields::Struct",

		CanonicalName: "Struct",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::Migration::Rename::RenameBatch",

		CanonicalName: "RenameBatch",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::Migration::Rename::RenameCertificateFields::Struct",

		CanonicalName: "Struct",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::Migration::Rename::RenameCertificate",

		CanonicalName: "RenameCertificate",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::SelfSolution::CertificateRow::CertificateRow::Struct",

		CanonicalName: "Struct",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::SelfSolution::CertificateRow::Certificate",

		CanonicalName: "Certificate",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::SelfSolution::ConformanceRow::ConformanceCheck::Struct",

		CanonicalName: "Struct",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::SelfSolution::ConformanceRow::ConformanceRow::Struct",

		CanonicalName: "Struct",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::SelfSolution::ConformanceRow::Conformance",

		CanonicalName: "Conformance",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::SelfSolution::Descriptor::SystemDescriptorRow::Struct",

		CanonicalName: "Struct",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::SelfSolution::Descriptor::SystemDescriptor",

		CanonicalName: "SystemDescriptor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::SelfSolution::EquivalenceRow::EquivalenceRow::Struct",

		CanonicalName: "Struct",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::SelfSolution::EquivalenceRow::Equivalence",

		CanonicalName: "Equivalence",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::SelfSolution::EvidenceRow::EvidenceRow::Struct",

		CanonicalName: "Struct",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::SelfSolution::EvidenceRow::Evidence",

		CanonicalName: "Evidence",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::SelfSolution::Operation::SolveRow::Struct",

		CanonicalName: "Struct",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::SelfSolution::Operation::Solve",

		CanonicalName: "Solve",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::SelfSolution::Operation::RealizeRow::Struct",

		CanonicalName: "Struct",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::SelfSolution::Operation::Realize",

		CanonicalName: "Realize",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::SelfSolution::Operation::VerifyFixedPointRow::Struct",

		CanonicalName: "Struct",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::SelfSolution::Operation::VerifyFixedPoint",

		CanonicalName: "VerifyFixedPoint",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::SelfSolution::ParityRow::ParityObligation::Struct",

		CanonicalName: "Struct",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::SelfSolution::ParityRow::ParityRow::Struct",

		CanonicalName: "Struct",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::SelfSolution::ParityRow::Parity",

		CanonicalName: "Parity",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::SelfSolution::RealizationRow::RealizationRow::Struct",

		CanonicalName: "Struct",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::SelfSolution::RealizationRow::Realization",

		CanonicalName: "Realization",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::SelfSolution::Register::SelfSolutionRegisterRow::Struct",

		CanonicalName: "Struct",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::SelfSolution::Register::SelfSolutionRegister",

		CanonicalName: "SelfSolutionRegister",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::SelfSolution::Report::ExactnessReportRow::Struct",

		CanonicalName: "Struct",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::SelfSolution::Report::ExactnessReport",

		CanonicalName: "ExactnessReport",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::SelfSolution::Root::SystemRow::Struct",

		CanonicalName: "Struct",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::SelfSolution::Root::System",

		CanonicalName: "System",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::SelfSolution::Scope::RequiredContainer::Struct",

		CanonicalName: "Struct",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::SelfSolution::Scope::ScopeRow::Struct",

		CanonicalName: "Struct",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::SelfSolution::Scope::Scope",

		CanonicalName: "Scope",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Scope",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::SelfSolution::Stability::FixedPointRow::Struct",

		CanonicalName: "Struct",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Carrier::Ontology::SelfSolution::Stability::FixedPoint",

		CanonicalName: "FixedPoint",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
];
