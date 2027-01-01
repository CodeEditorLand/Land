//! # Carrier::Ontology::Migration::Manifest::CarrierCore: Substrate/Carrier (Container/Carrier/Ontology core) declaration shard
//!
//! ## Contract
//!
//! - Static authored migration rows for first-party type declarations owned by
//!   Substrate/Carrier (Container/Carrier/Ontology core).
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

const P0: &str = "Substrate/Carrier/Source/CarrierModel.rs";

const P1: &str = "Substrate/Carrier/Source/ConnectorModel.rs";

const P2: &str = "Substrate/Carrier/Source/ContainerSchema.rs";

const P3: &str = "Substrate/Carrier/Source/FunctionalityModel.rs";

const P4: &str = "Substrate/Carrier/Source/LawModel.rs";

const P5: &str = "Substrate/Carrier/Source/MeasureModel.rs";

const P6: &str = "Substrate/Carrier/Source/MeasureRowModel.rs";

const P7: &str = "Substrate/Carrier/Source/Ontology/Capabilities.rs";

const P8: &str = "Substrate/Carrier/Source/Ontology/Classification.rs";

const P9: &str = "Substrate/Carrier/Source/Ontology/Descriptor.rs";

const P10: &str = "Substrate/Carrier/Source/Ontology/Identity.rs";

const P11: &str = "Substrate/Carrier/Source/Ontology/Instances.rs";

const P12: &str =
	"Substrate/Carrier/Source/Ontology/Migration/Classification.rs";

const P13: &str =
	"Substrate/Carrier/Source/Ontology/Migration/Compatibility.rs";

const P14: &str = "Substrate/Carrier/Source/Ontology/Migration/Entry.rs";

const P15: &str = "Substrate/Carrier/Source/Ontology/Migration/Manifest.rs";

const P16: &str = "Substrate/Carrier/Source/Ontology/Migration/Modules.rs";

const P17: &str = "Substrate/Carrier/Source/Ontology/Migration/Registry.rs";

const P18: &str = "Substrate/Carrier/Source/Ontology/Migration/Status.rs";

const P19: &str = "Substrate/Carrier/Source/Ontology/Registry.rs";

const P20: &str = "Substrate/Carrier/Source/Ontology/Relations.rs";

const P21: &str = "Substrate/Carrier/Source/Ontology/UniversalType.rs";

const P22: &str = "Substrate/Carrier/Source/PlaceholderModel.rs";

const P23: &str = "Substrate/Carrier/Source/RelationModel.rs";

const P24: &str = "Substrate/Carrier/Source/RowHelperModel.rs";

const P25: &str = "Substrate/Carrier/Source/SchemaModel.rs";

const P26: &str = "Substrate/Carrier/Source/TermModel.rs";

const P27: &str = "Substrate/Carrier/Source/AlembicModel.rs";

const P28: &str = "Substrate/Carrier/Source/Ontology/Framework.rs";

const P29: &str = "Substrate/Carrier/Source/Ontology/KindSeed.rs";

const P30: &str = "Substrate/Carrier/Source/Ontology/Migration/Rename.rs";

const P31: &str =
	"Substrate/Carrier/Source/Ontology/SelfSolution/CertificateRow.rs";

const P32: &str =
	"Substrate/Carrier/Source/Ontology/SelfSolution/ConformanceRow.rs";

const P33: &str =
	"Substrate/Carrier/Source/Ontology/SelfSolution/Descriptor.rs";

const P34: &str =
	"Substrate/Carrier/Source/Ontology/SelfSolution/EquivalenceRow.rs";

const P35: &str =
	"Substrate/Carrier/Source/Ontology/SelfSolution/EvidenceRow.rs";

const P36: &str = "Substrate/Carrier/Source/Ontology/SelfSolution/Operation.rs";

const P37: &str = "Substrate/Carrier/Source/Ontology/SelfSolution/ParityRow.rs";

const P38: &str =
	"Substrate/Carrier/Source/Ontology/SelfSolution/RealizationRow.rs";

const P39: &str = "Substrate/Carrier/Source/Ontology/SelfSolution/Register.rs";

const P40: &str = "Substrate/Carrier/Source/Ontology/SelfSolution/Report.rs";

const P41: &str = "Substrate/Carrier/Source/Ontology/SelfSolution/Root.rs";

const P42: &str = "Substrate/Carrier/Source/Ontology/SelfSolution/Scope.rs";

const P43: &str = "Substrate/Carrier/Source/Ontology/SelfSolution/Stability.rs";

pub static ENTRIES: &[MigrationEntry::Struct] = &[
	MigrationEntry::Struct {
		ID: "Carrier::CarrierModel::EntityId",

		CanonicalName: "EntityID",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Semantic_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::CarrierModel::TypeTag",

		CanonicalName: "TypeTag",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::CarrierModel::PlaceholderId",

		CanonicalName: "PlaceholderID",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Semantic_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::CarrierModel::LinkRef",

		CanonicalName: "LinkRef",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::CarrierModel::SortKind::Enum",

		CanonicalName: "SortKind",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreClosedModality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::CarrierModel::Sort",

		CanonicalName: "Sort",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreSort",

		Dependencies: &["SortKind"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::CarrierModel::SchemaFields::Struct",

		CanonicalName: "SchemaFields",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreCarrierRow",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::CarrierModel::OperationFields::Struct",

		CanonicalName: "OperationFields",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreCarrierRow",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::CarrierModel::EffectFields::Struct",

		CanonicalName: "EffectFields",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreCarrierRow",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::CarrierModel::ProcessFields::Struct",

		CanonicalName: "ProcessFields",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreCarrierRow",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::CarrierModel::Atom",

		CanonicalName: "Atom",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreAtom",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::CarrierModel::EntityKind::Enum",

		CanonicalName: "EntityKind",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreClosedModality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::CarrierModel::ContainerRef",

		CanonicalName: "ContainerRef",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreContainerRef",

		Dependencies: &["EntityID", "TypeTag", "Atom", "PlaceholderID"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::CarrierModel::Members",

		CanonicalName: "Members",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreCarrier_Collection",

		Dependencies: &["Container", "LinkRow"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::CarrierModel::ContainerGraph",

		CanonicalName: "ContainerGraph",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreCarrier_Graph",

		Dependencies: &["ContainerRef", "LinkRow", "Members"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::CarrierModel::ContainerFields::Struct",

		CanonicalName: "ContainerFields",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreCarrierRow",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::CarrierModel::Entity",

		CanonicalName: "Entity",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Carrier::CarrierModel::UniverseFields::Struct",

		CanonicalName: "UniverseFields",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreCarrierRow",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::CarrierModel::Carrier",

		CanonicalName: "Carrier",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreCarrier_Universal",

		Dependencies: &["Sort", "SortKind"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::CarrierModel::SchemaSort",

		CanonicalName: "SchemaSort",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreSort",

		Dependencies: &["Sort"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::CarrierModel::ValueSort",

		CanonicalName: "ValueSort",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreSort",

		Dependencies: &["Sort"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::CarrierModel::EntitySort",

		CanonicalName: "EntitySort",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreSort",

		Dependencies: &["Sort"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::CarrierModel::RefSort",

		CanonicalName: "RefSort",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreSort",

		Dependencies: &["Sort"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::CarrierModel::GraphSort",

		CanonicalName: "GraphSort",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreSort",

		Dependencies: &["Sort"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::CarrierModel::QuantitySort",

		CanonicalName: "QuantitySort",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreSort",

		Dependencies: &["Sort"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::CarrierModel::OperationSort",

		CanonicalName: "OperationSort",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreSort",

		Dependencies: &["Sort"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::CarrierModel::EffectSort",

		CanonicalName: "EffectSort",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreSort",

		Dependencies: &["Sort"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::CarrierModel::ProcessSort",

		CanonicalName: "ProcessSort",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreSort",

		Dependencies: &["Sort"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::CarrierModel::UniverseSort",

		CanonicalName: "UniverseSort",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreSort",

		Dependencies: &["Sort"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::CarrierModel::NodeKind::Enum",

		CanonicalName: "NodeKind",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreClosedModality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::ConnectorModel::ConnectorKind::Enum",

		CanonicalName: "ConnectorKind",

		OldPath: P1,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreClosedModality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::ConnectorModel::ConnectorFields::Struct",

		CanonicalName: "ConnectorFields",

		OldPath: P1,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreCarrierRow",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::ConnectorModel::Connector",

		CanonicalName: "Connector",

		OldPath: P1,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::ConnectorModel::ProjectionKind::Enum",

		CanonicalName: "ProjectionKind",

		OldPath: P1,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreClosedModality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::ConnectorModel::ProjectionFields::Struct",

		CanonicalName: "ProjectionFields",

		OldPath: P1,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreCarrierRow",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::ConnectorModel::Projection",

		CanonicalName: "Projection",

		OldPath: P1,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::NoticeStatus::Enum",

		CanonicalName: "NoticeStatus",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreClosedModality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::NoticeId",

		CanonicalName: "NoticeID",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Semantic_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::NoticeKey",

		CanonicalName: "NoticeKey",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::NoticeKind",

		CanonicalName: "NoticeKind",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::NoticePattern",

		CanonicalName: "NoticePattern",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::NoticeState",

		CanonicalName: "NoticeState",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::NoticePolicy",

		CanonicalName: "RuleFields",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::NoticeAuthority",

		CanonicalName: "NoticeAuthority",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::Rule",

		CanonicalName: "RuleFields",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::Origin",

		CanonicalName: "OriginFields",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::Measure",

		CanonicalName: "ContainerMeasure",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::Context",

		CanonicalName: "ContextFields",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::Ability",

		CanonicalName: "AbilityFields",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::View",

		CanonicalName: "ViewFields",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::Store",

		CanonicalName: "StoreFields",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::Layout",

		CanonicalName: "LayoutFields",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::Shape",

		CanonicalName: "ShapeFields",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::NoticeOrigin",

		CanonicalName: "OriginFields",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::NoticeMeasure",

		CanonicalName: "ContainerMeasure",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::NoticeContext",

		CanonicalName: "ContextFields",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::NoticeLink",

		CanonicalName: "LinkFields",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::NoticeAbility",

		CanonicalName: "AbilityFields",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::NoticeView",

		CanonicalName: "ViewFields",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::NoticeStore",

		CanonicalName: "StoreFields",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::NoticeLayout",

		CanonicalName: "LayoutFields",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::NoticeWire",

		CanonicalName: "WireFields",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::NoticeShape",

		CanonicalName: "ShapeFields",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::NoticeSubject",

		CanonicalName: "NoticeSubject",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::ChannelKind::Enum",

		CanonicalName: "ChannelKind",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreClosedModality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::Channel",

		CanonicalName: "Channel",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreChannel",

		Dependencies: &[
			"ChannelKind",
			"NoticeChannelRoute",
			"NoticeChannelDelivery",
		],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::NoticeChannelRoute",

		CanonicalName: "NoticeChannelRoute",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreChannel",

		Dependencies: &["Channel"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::NoticeChannelDelivery",

		CanonicalName: "NoticeChannelDelivery",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreChannel",

		Dependencies: &["Channel"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::NoticeFacet::Enum",

		CanonicalName: "NoticeFacet",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreClosedModality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::FacetRow::Struct",

		CanonicalName: "FacetRow",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreCarrierRow",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::NoFacets",

		CanonicalName: "NoFacets",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreCarrier_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::Facets",

		CanonicalName: "Facets",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreFacets",

		Dependencies: &["Facet", "NoticeFacet"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::Kind",

		CanonicalName: "Kind",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreKind",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::Container",

		CanonicalName: "Container",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreContainer",

		Dependencies: &["Kind", "NoticeID", "NoticeStatus"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::FunctionalityModel::FunctionalityFamily::Enum",

		CanonicalName: "FunctionalityFamily",

		OldPath: P3,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreClosedModality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::FunctionalityModel::FunctionalityPrimitive::Enum",

		CanonicalName: "FunctionalityPrimitive",

		OldPath: P3,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreClosedModality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::FunctionalityModel::FunctionalityPlane::Enum",

		CanonicalName: "FunctionalityPlane",

		OldPath: P3,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreClosedModality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::FunctionalityModel::FunctionalityGeneration::Enum",

		CanonicalName: "FunctionalityGeneration",

		OldPath: P3,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreClosedModality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::FunctionalityModel::FunctionalityFields::Struct",

		CanonicalName: "FunctionalityFields",

		OldPath: P3,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreCarrierRow",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::FunctionalityModel::Functionality",

		CanonicalName: "Functionality",

		OldPath: P3,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::FunctionalityModel::FunctionalityRow",

		CanonicalName: "FunctionalityRow",

		OldPath: P3,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::FunctionalityModel::FunctionalityRegistryRow::Struct",

		CanonicalName: "FunctionalityRegistryRow",

		OldPath: P3,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreCarrierRow",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::FunctionalityModel::FunctionalityRegistry",

		CanonicalName: "FunctionalityRegistry",

		OldPath: P3,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::FunctionalityModel::FunctionalitySeed",

		CanonicalName: "FunctionalitySeed",

		OldPath: P3,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::LawModel::LawFamily::Enum",

		CanonicalName: "LawFamily",

		OldPath: P4,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreClosedModality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::LawModel::LawKind::Enum",

		CanonicalName: "LawKind",

		OldPath: P4,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreClosedModality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::LawModel::LawFields::Struct",

		CanonicalName: "LawFields",

		OldPath: P4,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreCarrierRow",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::LawModel::LawRow",

		CanonicalName: "LawRow",

		OldPath: P4,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::LawModel::LawViolation",

		CanonicalName: "LawViolation",

		OldPath: P4,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::MeasureModel::ContainerUnit",

		CanonicalName: "ContainerUnit",

		OldPath: P5,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreMeasure_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::MeasureModel::ContainerCount",

		CanonicalName: "ContainerCount",

		OldPath: P5,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreMeasure_Atom",

		Dependencies: &["ContainerUnit"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::MeasureModel::ContainerWeight",

		CanonicalName: "ContainerWeight",

		OldPath: P5,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreMeasure_Atom",

		Dependencies: &["ContainerUnit"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::MeasureModel::ContainerRatio",

		CanonicalName: "ContainerRatio",

		OldPath: P5,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreMeasure_Atom",

		Dependencies: &["ContainerCount"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::MeasureModel::ContainerDimension::Enum",

		CanonicalName: "ContainerDimension",

		OldPath: P5,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreClosedModality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::MeasureModel::QuantityDimension",

		CanonicalName: "QuantityDimension",

		OldPath: P5,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreMeasure_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::MeasureModel::ContainerQuantity",

		CanonicalName: "ContainerQuantity",

		OldPath: P5,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreMeasure_Atom",

		Dependencies: &["ContainerUnit", "QuantityDimension"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::MeasureModel::ContainerRange",

		CanonicalName: "ContainerRange",

		OldPath: P5,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreMeasure_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::MeasureModel::ContainerDelta",

		CanonicalName: "ContainerDelta",

		OldPath: P5,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreMeasure_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::MeasureModel::ContainerRate",

		CanonicalName: "ContainerRate",

		OldPath: P5,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreMeasure_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::MeasureModel::ContainerScore",

		CanonicalName: "ContainerScore",

		OldPath: P5,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreMeasure_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::MeasureModel::ContainerMeasure",

		CanonicalName: "ContainerMeasure",

		OldPath: P5,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreMeasure_Container",

		Dependencies: &[
			"ContainerUnit",
			"ContainerCount",
			"ContainerWeight",
			"ContainerRatio",
		],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::MeasureModel::ContainerSample",

		CanonicalName: "ContainerSample",

		OldPath: P5,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreMeasure_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::MeasureModel::ContainerSeries",

		CanonicalName: "ContainerSeries",

		OldPath: P5,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreMeasure_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::MeasureModel::ContainerHistogram",

		CanonicalName: "ContainerHistogram",

		OldPath: P5,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreMeasure_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::MeasureRowModel::ContainerMeasureErrorKind::Enum",

		CanonicalName: "ContainerMeasureErrorKind",

		OldPath: P6,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreClosedModality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::MeasureRowModel::ContainerMeasureError",

		CanonicalName: "ContainerMeasureError",

		OldPath: P6,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::Capabilities::Capability::Enum",

		CanonicalName: "Capability",

		OldPath: P7,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreClosedModality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::Capabilities::CapabilityProfile::Struct",

		CanonicalName: "CapabilityProfile",

		OldPath: P7,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreCarrierRow",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::Classification::MetaType::Enum",

		CanonicalName: "MetaType",

		OldPath: P8,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreClosedModality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::Classification::TypeFamily::Enum",

		CanonicalName: "TypeFamily",

		OldPath: P8,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreClosedModality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::Classification::TypeCategory::Enum",

		CanonicalName: "TypeCategory",

		OldPath: P8,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreClosedModality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::Classification::TypeRole::Enum",

		CanonicalName: "TypeRole",

		OldPath: P8,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreClosedModality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::Descriptor::Slot::Enum",

		CanonicalName: "Slot",

		OldPath: P9,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreClosedModality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::Descriptor::TypeField",

		CanonicalName: "TypeField",

		OldPath: P9,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreOntology_Field",

		Dependencies: &["TypeID", "TypeRole", "NoticeFacet"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::Descriptor::FieldDescriptor",

		CanonicalName: "TypeField",

		OldPath: P9,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::Descriptor::SlotDescriptor",

		CanonicalName: "SlotDescriptor",

		OldPath: P9,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreOntology_Slot",

		Dependencies: &["Slot", "TypeID", "NoticeFacet"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::Descriptor::TypeDescriptorRow::Struct",

		CanonicalName: "TypeDescriptorRow",

		OldPath: P9,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreCarrierRow",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::Descriptor::TypeDescriptorKind",

		CanonicalName: "TypeDescriptorKind",

		OldPath: P9,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreOntology_Schema",

		Dependencies: &["Kind", "TypeDescriptorRow"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::Descriptor::TypeDescriptor",

		CanonicalName: "TypeDescriptor",

		OldPath: P9,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::Identity::TypeID",

		CanonicalName: "TypeID",

		OldPath: P10,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreOntology_Semantic",

		Dependencies: &["NoticeID"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::Identity::FamilyID",

		CanonicalName: "FamilyID",

		OldPath: P10,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreOntology_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::Identity::TypeName",

		CanonicalName: "TypeName",

		OldPath: P10,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreOntology_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::Instances::TypeInstance",

		CanonicalName: "TypeInstance",

		OldPath: P11,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreOntology_Instance",

		Dependencies: &["Container", "TypeSchema"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::Instances::TypeInstanceID",

		CanonicalName: "TypeID",

		OldPath: P11,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::Migration::Classification::ClassificationID",

		CanonicalName: "ClassificationID",

		OldPath: P12,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::Migration::Classification::MigrationClassification::Struct",

		CanonicalName: "MigrationClassification",

		OldPath: P12,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreCarrierRow",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::Migration::Compatibility::CompatibilityRequirement::Enum",

		CanonicalName: "CompatibilityRequirement",

		OldPath: P13,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreClosedModality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::Migration::Entry::DeclarationKind::Enum",

		CanonicalName: "DeclarationKind",

		OldPath: P14,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreClosedModality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::Migration::Entry::DeclarationOrigin::Enum",

		CanonicalName: "DeclarationOrigin",

		OldPath: P14,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreClosedModality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::Migration::Entry::FieldChange::Enum",

		CanonicalName: "FieldChange",

		OldPath: P14,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreClosedModality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::Migration::Entry::FieldTransitionRow::Struct",

		CanonicalName: "FieldTransitionRow",

		OldPath: P14,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreCarrierRow",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::Migration::Entry::MigrationEntry::Struct",

		CanonicalName: "MigrationEntry",

		OldPath: P14,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreCarrierRow",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::Migration::Entry::MigrationEntryRow::Struct",

		CanonicalName: "MigrationEntryRow",

		OldPath: P14,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreCarrierRow",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::Migration::Manifest::ShardRow::Struct",

		CanonicalName: "ShardRow",

		OldPath: P15,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreCarrierRow",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::Migration::Modules::ModuleFileRow::Struct",

		CanonicalName: "ModuleFileRow",

		OldPath: P16,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreCarrierRow",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::Migration::Modules::ModuleShardRow::Struct",

		CanonicalName: "ModuleShardRow",

		OldPath: P16,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreCarrierRow",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::Migration::Registry::MigrationSummary::Struct",

		CanonicalName: "MigrationSummary",

		OldPath: P17,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreCarrierRow",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::Migration::Registry::MigrationRegistry::Struct",

		CanonicalName: "MigrationRegistry",

		OldPath: P17,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreCarrierRow",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::Migration::Status::MigrationStatus::Enum",

		CanonicalName: "MigrationStatus",

		OldPath: P18,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreClosedModality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::Registry::TypeRegistryRow::Struct",

		CanonicalName: "TypeRegistryRow",

		OldPath: P19,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreCarrierRow",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::Registry::TypeRegistryKind",

		CanonicalName: "TypeRegistryKind",

		OldPath: P19,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreOntology_Schema",

		Dependencies: &["Kind", "TypeRegistryRow"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::Registry::TypeRegistry",

		CanonicalName: "TypeRegistry",

		OldPath: P19,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreOntology_Registry",

		Dependencies: &[
			"Container",
			"TypeRegistryKind",
			"TypeDescriptor",
			"TypeGraph",
		],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::Registry::TypeGraphRow::Struct",

		CanonicalName: "TypeGraphRow",

		OldPath: P19,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreCarrierRow",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::Registry::TypeGraphKind",

		CanonicalName: "TypeGraphKind",

		OldPath: P19,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreOntology_Schema",

		Dependencies: &["Kind", "TypeGraphRow"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::Registry::TypeGraph",

		CanonicalName: "TypeGraph",

		OldPath: P19,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreOntology_Graph",

		Dependencies: &[
			"Container",
			"TypeGraphKind",
			"TypeDescriptor",
			"TypeRelationRow",
		],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::Relations::TypeRelationRow::Struct",

		CanonicalName: "TypeRelationRow",

		OldPath: P20,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreCarrierRow",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::Relations::TypeLink",

		CanonicalName: "TypeLink",

		OldPath: P20,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreOntology_Link",

		Dependencies: &["Link", "RelationKind"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::Relations::TypeEdge",

		CanonicalName: "TypeLink",

		OldPath: P20,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::Relations::TypeLinkRow",

		CanonicalName: "RelationRow",

		OldPath: P20,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::UniversalType::UniversalTypeRow::Struct",

		CanonicalName: "UniversalTypeRow",

		OldPath: P21,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreCarrierRow",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::UniversalType::UniversalTypeKind",

		CanonicalName: "UniversalTypeKind",

		OldPath: P21,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreOntology_Schema",

		Dependencies: &["Kind", "UniversalTypeRow"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::UniversalType::UniversalType",

		CanonicalName: "UniversalType",

		OldPath: P21,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreOntology_Universal",

		Dependencies: &["Container", "UniversalTypeKind", "TypeDescriptor"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::PlaceholderModel::PlaceholderState::Enum",

		CanonicalName: "PlaceholderState",

		OldPath: P22,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreClosedModality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::PlaceholderModel::PlaceholderFields::Struct",

		CanonicalName: "PlaceholderFields",

		OldPath: P22,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreCarrierRow",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::PlaceholderModel::PlaceholderKind",

		CanonicalName: "PlaceholderKind",

		OldPath: P22,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CorePlaceholder",

		Dependencies: &["Kind"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::RelationModel::RelationKind::Enum",

		CanonicalName: "RelationKind",

		OldPath: P23,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreClosedModality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::RelationModel::Relation",

		CanonicalName: "Relation",

		OldPath: P23,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Relation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::RelationModel::RelationRow::Struct",

		CanonicalName: "RelationRow",

		OldPath: P23,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreCarrierRow",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::RelationModel::LinkRow",

		CanonicalName: "RelationRow",

		OldPath: P23,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Carrier::RelationModel::RelationSubject",

		CanonicalName: "RelationSubject",

		OldPath: P23,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreRelationSubject",

		Dependencies: &["Kind", "RelationKind"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::RowHelperModel::ContainerRow",

		CanonicalName: "ContainerRow",

		OldPath: P24,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::SchemaModel::MeasurementRowFields::Struct",

		CanonicalName: "MeasurementRowFields",

		OldPath: P25,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreCarrierRow",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::SchemaModel::InstrumentRowFields::Struct",

		CanonicalName: "InstrumentRowFields",

		OldPath: P25,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreCarrierRow",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::SchemaModel::OperationRowFields::Struct",

		CanonicalName: "OperationRowFields",

		OldPath: P25,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreCarrierRow",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::SchemaModel::BoundaryRowFields::Struct",

		CanonicalName: "BoundaryRowFields",

		OldPath: P25,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreCarrierRow",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::SchemaModel::RuntimeRowFields::Struct",

		CanonicalName: "RuntimeRowFields",

		OldPath: P25,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreCarrierRow",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::SchemaModel::CollectionRowFields::Struct",

		CanonicalName: "CollectionRowFields",

		OldPath: P25,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreCarrierRow",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::SchemaModel::NestKind",

		CanonicalName: "NestKind",

		OldPath: P25,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::SchemaModel::UniverseKind",

		CanonicalName: "UniverseKind",

		OldPath: P25,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::SchemaModel::PlaceholderRow",

		CanonicalName: "PlaceholderRow",

		OldPath: P25,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::TermModel::TermEffect::Struct",

		CanonicalName: "TermEffect",

		OldPath: P26,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreCarrierRow",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::TermModel::TermRewrite::Struct",

		CanonicalName: "TermRewrite",

		OldPath: P26,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreCarrierRow",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::TermModel::TermProof::Struct",

		CanonicalName: "TermProof",

		OldPath: P26,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreCarrierRow",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::TermModel::Term",

		CanonicalName: "Term",

		OldPath: P26,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::TermModel::Algebra",

		CanonicalName: "Algebra",

		OldPath: P26,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::TermModel::Morphism",

		CanonicalName: "Morphism",

		OldPath: P26,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::TermModel::IdentityMorphism",

		CanonicalName: "IdentityMorphism",

		OldPath: P26,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::CarrierModel::Children",

		CanonicalName: "Members",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Carrier::CarrierModel::ContainerBody",

		CanonicalName: "ContainerFields",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Carrier::CarrierModel::Nest",

		CanonicalName: "Nest",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreContainerAlias",

		Dependencies: &["Container", "ContainerKind"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::CarrierModel::Universe",

		CanonicalName: "Universe",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreCarrier_Universal",

		Dependencies: &["Container", "UniverseFields"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::CarrierModel::EntityCarrier",

		CanonicalName: "EntityCarrier",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreCarrier_Entity",

		Dependencies: &["Carrier", "EntitySort", "Entity"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::ChannelNotice",

		CanonicalName: "ChannelNotice",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreChannel",

		Dependencies: &["Channel", "ChannelSubject"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::ChannelKindValue",

		CanonicalName: "ChannelKind",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::ChannelKindType",

		CanonicalName: "ChannelKind",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::ChannelId",

		CanonicalName: "ChannelID",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Semantic_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::ChannelKey",

		CanonicalName: "ChannelKey",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::Route",

		CanonicalName: "Route",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::Table",

		CanonicalName: "Table",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::Dispatch",

		CanonicalName: "Dispatch",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::Policy",

		CanonicalName: "Policy",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::Filter",

		CanonicalName: "Filter",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::Subscriber",

		CanonicalName: "Subscriber",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::Direction",

		CanonicalName: "Direction",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::Scope",

		CanonicalName: "Scope",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::Correlation",

		CanonicalName: "Correlation",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::Sequence",

		CanonicalName: "Sequence",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::Retention",

		CanonicalName: "Retention",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::Backpressure",

		CanonicalName: "Backpressure",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::Ack",

		CanonicalName: "Ack",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::Reply",

		CanonicalName: "Reply",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::Wire",

		CanonicalName: "Wire",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::Codec",

		CanonicalName: "Codec",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::Event",

		CanonicalName: "Event",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::Message",

		CanonicalName: "Message",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::NoticeChannel",

		CanonicalName: "Channel",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::IdentityFacet",

		CanonicalName: "Facet",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::FacetsFacet",

		CanonicalName: "Facet",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::MetadataFacet",

		CanonicalName: "Facet",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::LifecycleFacet",

		CanonicalName: "Facet",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::ObservationFacet",

		CanonicalName: "Facet",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::SecurityFacet",

		CanonicalName: "Facet",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::VersionFacet",

		CanonicalName: "Facet",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::PresentationFacet",

		CanonicalName: "Facet",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::TestEvidenceFacet",

		CanonicalName: "Facet",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::DeliveryFacet",

		CanonicalName: "Facet",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::ProcessFacet",

		CanonicalName: "Facet",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::CompositionFacet",

		CanonicalName: "Facet",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::KnowledgeFacet",

		CanonicalName: "Facet",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::BufferFacet",

		CanonicalName: "Facet",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::CompatibilityFacet",

		CanonicalName: "Facet",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::PerformanceFacet",

		CanonicalName: "Facet",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::LocalizationFacet",

		CanonicalName: "Facet",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::EnvironmentFacet",

		CanonicalName: "Facet",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::SessionFacet",

		CanonicalName: "Facet",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::AuditFacet",

		CanonicalName: "Facet",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::FeatureFacet",

		CanonicalName: "Facet",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::ConflictFacet",

		CanonicalName: "Facet",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::DiagnosticsFacet",

		CanonicalName: "Facet",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::ExtensionFacet",

		CanonicalName: "Facet",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::IdentityAccessFacet",

		CanonicalName: "Facet",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::NoticeFacets",

		CanonicalName: "Facets",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::Facet",

		CanonicalName: "Facet",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreFacet",

		Dependencies: &["Container", "FacetKind", "FacetRow"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::FacetCollection",

		CanonicalName: "Facets",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::Row",

		CanonicalName: "Container",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::Notice",

		CanonicalName: "Container",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Carrier::ContainerSchema::Item",

		CanonicalName: "Container",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Carrier::MeasureModel::ContainerSpan",

		CanonicalName: "ContainerSpan",

		OldPath: P5,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::MeasureModel::ContainerWindow",

		CanonicalName: "ContainerWindow",

		OldPath: P5,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::MeasureModel::ContainerDiff",

		CanonicalName: "ContainerDiff",

		OldPath: P5,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::MeasureModel::ContainerChangeSet",

		CanonicalName: "ContainerChangeSet",

		OldPath: P5,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::MeasureModel::ContainerDistribution",

		CanonicalName: "ContainerDistribution",

		OldPath: P5,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::PlaceholderModel::Placeholder",

		CanonicalName: "Placeholder",

		OldPath: P22,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CorePlaceholder",

		Dependencies: &["Container", "PlaceholderState", "PlaceholderFields"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::RelationModel::Link",

		CanonicalName: "Link",

		OldPath: P23,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "CoreLink",

		Dependencies: &["Container", "RelationSubject"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::RelationModel::Edge",

		CanonicalName: "Link",

		OldPath: P23,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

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
	MigrationEntry::Struct {
		ID: "Carrier::RelationModel::ContainsLink",

		CanonicalName: "ContainsLink",

		OldPath: P23,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Link",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::RelationModel::PartOfLink",

		CanonicalName: "PartOfLink",

		OldPath: P23,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Link",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::AlembicModel::AlembicFlowFields::Struct",

		CanonicalName: "Struct",

		OldPath: P27,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::AlembicModel::AlembicFlow",

		CanonicalName: "AlembicFlow",

		OldPath: P27,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::AlembicModel::AlembicRegisterRow::Struct",

		CanonicalName: "Struct",

		OldPath: P27,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::AlembicModel::AlembicRegister",

		CanonicalName: "AlembicRegister",

		OldPath: P27,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::AlembicModel::AlembicBenchmark",

		CanonicalName: "AlembicBenchmark",

		OldPath: P27,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::AlembicModel::AlembicBenchmarkReportRow::Struct",

		CanonicalName: "Struct",

		OldPath: P27,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::AlembicModel::AlembicBenchmarkReport",

		CanonicalName: "AlembicBenchmarkReport",

		OldPath: P27,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::AlembicModel::AlembicSeedRow",

		CanonicalName: "AlembicSeedRow",

		OldPath: P27,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::Framework::FrameworkDescriptorRow::Struct",

		CanonicalName: "Struct",

		OldPath: P28,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::Framework::FrameworkDescriptorKind",

		CanonicalName: "FrameworkDescriptorKind",

		OldPath: P28,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::Framework::FrameworkDescriptor",

		CanonicalName: "FrameworkDescriptor",

		OldPath: P28,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::KindSeed::KindMarkerRow::Struct",

		CanonicalName: "Struct",

		OldPath: P29,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::Migration::Rename::PropagationMapFields::Struct",

		CanonicalName: "Struct",

		OldPath: P30,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::Migration::Rename::PropagationMap",

		CanonicalName: "PropagationMap",

		OldPath: P30,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::Migration::Rename::PinUpstreamFields::Struct",

		CanonicalName: "Struct",

		OldPath: P30,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::Migration::Rename::PinUpstream",

		CanonicalName: "PinUpstream",

		OldPath: P30,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::Migration::Rename::RenameBatchFields::Struct",

		CanonicalName: "Struct",

		OldPath: P30,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::Migration::Rename::RenameBatch",

		CanonicalName: "RenameBatch",

		OldPath: P30,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::Migration::Rename::RenameCertificateFields::Struct",

		CanonicalName: "Struct",

		OldPath: P30,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::Migration::Rename::RenameCertificate",

		CanonicalName: "RenameCertificate",

		OldPath: P30,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::SelfSolution::CertificateRow::CertificateRow::Struct",

		CanonicalName: "Struct",

		OldPath: P31,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::SelfSolution::CertificateRow::Certificate",

		CanonicalName: "Certificate",

		OldPath: P31,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::SelfSolution::ConformanceRow::ConformanceCheck::Struct",

		CanonicalName: "Struct",

		OldPath: P32,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::SelfSolution::ConformanceRow::ConformanceRow::Struct",

		CanonicalName: "Struct",

		OldPath: P32,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::SelfSolution::ConformanceRow::Conformance",

		CanonicalName: "Conformance",

		OldPath: P32,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::SelfSolution::Descriptor::SystemDescriptorRow::Struct",

		CanonicalName: "Struct",

		OldPath: P33,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::SelfSolution::Descriptor::SystemDescriptor",

		CanonicalName: "SystemDescriptor",

		OldPath: P33,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::SelfSolution::EquivalenceRow::EquivalenceRow::Struct",

		CanonicalName: "Struct",

		OldPath: P34,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::SelfSolution::EquivalenceRow::Equivalence",

		CanonicalName: "Equivalence",

		OldPath: P34,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::SelfSolution::EvidenceRow::EvidenceRow::Struct",

		CanonicalName: "Struct",

		OldPath: P35,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::SelfSolution::EvidenceRow::Evidence",

		CanonicalName: "Evidence",

		OldPath: P35,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::SelfSolution::Operation::SolveRow::Struct",

		CanonicalName: "Struct",

		OldPath: P36,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::SelfSolution::Operation::Solve",

		CanonicalName: "Solve",

		OldPath: P36,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::SelfSolution::Operation::RealizeRow::Struct",

		CanonicalName: "Struct",

		OldPath: P36,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::SelfSolution::Operation::Realize",

		CanonicalName: "Realize",

		OldPath: P36,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::SelfSolution::Operation::VerifyFixedPointRow::Struct",

		CanonicalName: "Struct",

		OldPath: P36,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::SelfSolution::Operation::VerifyFixedPoint",

		CanonicalName: "VerifyFixedPoint",

		OldPath: P36,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::SelfSolution::ParityRow::ParityObligation::Struct",

		CanonicalName: "Struct",

		OldPath: P37,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::SelfSolution::ParityRow::ParityRow::Struct",

		CanonicalName: "Struct",

		OldPath: P37,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::SelfSolution::ParityRow::Parity",

		CanonicalName: "Parity",

		OldPath: P37,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::SelfSolution::RealizationRow::RealizationRow::Struct",

		CanonicalName: "Struct",

		OldPath: P38,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::SelfSolution::RealizationRow::Realization",

		CanonicalName: "Realization",

		OldPath: P38,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::SelfSolution::Register::SelfSolutionRegisterRow::Struct",

		CanonicalName: "Struct",

		OldPath: P39,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::SelfSolution::Register::SelfSolutionRegister",

		CanonicalName: "SelfSolutionRegister",

		OldPath: P39,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::SelfSolution::Report::ExactnessReportRow::Struct",

		CanonicalName: "Struct",

		OldPath: P40,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::SelfSolution::Report::ExactnessReport",

		CanonicalName: "ExactnessReport",

		OldPath: P40,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::SelfSolution::Root::SystemRow::Struct",

		CanonicalName: "Struct",

		OldPath: P41,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::SelfSolution::Root::System",

		CanonicalName: "System",

		OldPath: P41,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::SelfSolution::Scope::RequiredContainer::Struct",

		CanonicalName: "Struct",

		OldPath: P42,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::SelfSolution::Scope::ScopeRow::Struct",

		CanonicalName: "Struct",

		OldPath: P42,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::SelfSolution::Scope::Scope",

		CanonicalName: "Scope",

		OldPath: P42,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Scope",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::SelfSolution::Stability::FixedPointRow::Struct",

		CanonicalName: "Struct",

		OldPath: P43,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::Ontology::SelfSolution::Stability::FixedPoint",

		CanonicalName: "FixedPoint",

		OldPath: P43,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
];
