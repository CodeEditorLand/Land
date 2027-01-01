//! # Carrier::Ontology::Migration::Modules::CarrierCore: Substrate/Carrier (Container/Carrier/Ontology core) module inventory shard
//!
//! ## Contract
//!
//! - File-granular module inventory rows for module files owned by
//!   Substrate/Carrier (Container/Carrier/Ontology core); each row records the
//!   file path, its inline module names and the shared namespace
//!   classification.
//!
//! ## Limits
//!
//! - Data only; validation lives in `Validation::Validate_Modules`.
use super::{super::Entry::DeclarationOrigin, ModuleFileRow};

const P0: &str = "Substrate/Carrier/Source/CarrierModel.rs";

const P1: &str = "Substrate/Carrier/Source/ConnectorModel.rs";

const P2: &str = "Substrate/Carrier/Source/ContainerSchema.rs";

const P3: &str = "Substrate/Carrier/Source/FunctionalityModel.rs";

const P4: &str = "Substrate/Carrier/Source/LawModel.rs";

const P5: &str = "Substrate/Carrier/Source/Library.rs";

const P6: &str = "Substrate/Carrier/Source/MeasureRowModel.rs";

const P7: &str = "Substrate/Carrier/Source/Ontology/Capabilities.rs";

const P8: &str = "Substrate/Carrier/Source/Ontology/Classification.rs";

const P9: &str = "Substrate/Carrier/Source/Ontology/Descriptor.rs";

const P10: &str =
	"Substrate/Carrier/Source/Ontology/Migration/Classification.rs";

const P11: &str =
	"Substrate/Carrier/Source/Ontology/Migration/Compatibility.rs";

const P12: &str = "Substrate/Carrier/Source/Ontology/Migration/Entry.rs";

const P13: &str = "Substrate/Carrier/Source/Ontology/Migration/Manifest.rs";

const P14: &str = "Substrate/Carrier/Source/Ontology/Migration/Modules.rs";

const P15: &str = "Substrate/Carrier/Source/Ontology/Migration/Registry.rs";

const P16: &str = "Substrate/Carrier/Source/Ontology/Migration/Status.rs";

const P17: &str = "Substrate/Carrier/Source/Ontology/Migration.rs";

const P18: &str = "Substrate/Carrier/Source/Ontology/Registry.rs";

const P19: &str = "Substrate/Carrier/Source/Ontology/Relations.rs";

const P20: &str = "Substrate/Carrier/Source/Ontology/UniversalType.rs";

const P21: &str = "Substrate/Carrier/Source/Ontology.rs";

const P22: &str = "Substrate/Carrier/Source/PlaceholderModel.rs";

const P23: &str = "Substrate/Carrier/Source/RelationModel.rs";

const P24: &str = "Substrate/Carrier/Source/SchemaModel.rs";

const P25: &str = "Substrate/Carrier/Source/TermModel.rs";

const P26: &str = "Substrate/Carrier/Test/Ontology.rs";

const P27: &str = "Substrate/Carrier/Source/AlembicModel.rs";

const P28: &str = "Substrate/Carrier/Source/Ontology/Framework.rs";

const P29: &str = "Substrate/Carrier/Source/Ontology/KindSeed.rs";

const P30: &str = "Substrate/Carrier/Source/Ontology/Migration/Rename.rs";

const P31: &str = "Substrate/Carrier/Source/Ontology/SelfSolution.rs";

const P32: &str =
	"Substrate/Carrier/Source/Ontology/SelfSolution/CertificateRow.rs";

const P33: &str =
	"Substrate/Carrier/Source/Ontology/SelfSolution/ConformanceRow.rs";

const P34: &str =
	"Substrate/Carrier/Source/Ontology/SelfSolution/Descriptor.rs";

const P35: &str =
	"Substrate/Carrier/Source/Ontology/SelfSolution/EquivalenceRow.rs";

const P36: &str =
	"Substrate/Carrier/Source/Ontology/SelfSolution/EvidenceRow.rs";

const P37: &str = "Substrate/Carrier/Source/Ontology/SelfSolution/Operation.rs";

const P38: &str = "Substrate/Carrier/Source/Ontology/SelfSolution/ParityRow.rs";

const P39: &str =
	"Substrate/Carrier/Source/Ontology/SelfSolution/RealizationRow.rs";

const P40: &str = "Substrate/Carrier/Source/Ontology/SelfSolution/Register.rs";

const P41: &str = "Substrate/Carrier/Source/Ontology/SelfSolution/Report.rs";

const P42: &str = "Substrate/Carrier/Source/Ontology/SelfSolution/Root.rs";

const P43: &str = "Substrate/Carrier/Source/Ontology/SelfSolution/Scope.rs";

const P44: &str = "Substrate/Carrier/Source/Ontology/SelfSolution/Stability.rs";

const P45: &str = "Substrate/Carrier/Test/Alembic.rs";

const P46: &str = "Substrate/Carrier/Test/Law.rs";

pub static FILES: &[ModuleFileRow::Struct] = &[
	ModuleFileRow::Struct {
		Path: P0,

		Modules: &[
			"EffectFields",
			"OperationFields",
			"ProcessFields",
			"SchemaFields",
			"SortKind",
		],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1,

		Modules: &[
			"ConnectorFields",
			"ConnectorKind",
			"ProjectionFields",
			"ProjectionKind",
		],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P2,

		Modules: &["NoticeStatus"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P3,

		Modules: &[
			"FunctionalityFamily",
			"FunctionalityFields",
			"FunctionalityGeneration",
			"FunctionalityPlane",
			"FunctionalityPrimitive",
			"FunctionalityRegistryRow",
		],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P4,

		Modules: &["LawFamily", "LawFields", "LawKind"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P5,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P6,

		Modules: &["ContainerMeasureErrorKind"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P7,

		Modules: &["Capability", "CapabilityProfile"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P8,

		Modules: &["MetaType", "TypeCategory", "TypeFamily", "TypeRole"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P9,

		Modules: &["Slot", "TypeDescriptorRow"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P10,

		Modules: &["MigrationClassification"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P11,

		Modules: &["CompatibilityRequirement"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P12,

		Modules: &[
			"DeclarationKind",
			"DeclarationOrigin",
			"FieldChange",
			"FieldTransitionRow",
			"MigrationEntry",
			"MigrationEntryRow",
		],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P13,

		Modules: &["ShardRow"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P14,

		Modules: &["ModuleFileRow", "ModuleShardRow"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P15,

		Modules: &["MigrationRegistry", "MigrationSummary"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P16,

		Modules: &["MigrationStatus"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P17,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P18,

		Modules: &["TypeGraphRow", "TypeRegistryRow"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P19,

		Modules: &["TypeRelation", "TypeRelationRow"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P20,

		Modules: &["UniversalTypeRow"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P21,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P22,

		Modules: &["PlaceholderFields", "PlaceholderState"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P23,

		Modules: &["RelationKind", "RelationRow"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P24,

		Modules: &[
			"BoundaryRowFields",
			"CollectionRowFields",
			"InstrumentRowFields",
			"MeasurementRowFields",
			"OperationRowFields",
			"RuntimeRowFields",
		],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P25,

		Modules: &["TermEffect", "TermProof", "TermRewrite"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P26,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P27,

		Modules: &[
			"AlembicBenchmarkReportRow",
			"AlembicFlowFields",
			"AlembicRegisterRow",
		],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P28,

		Modules: &["FrameworkDescriptorRow"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P29,

		Modules: &["KindMarkerRow"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P30,

		Modules: &[
			"PinUpstreamFields",
			"PropagationMapFields",
			"RenameBatchFields",
			"RenameCertificateFields",
		],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P31,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P32,

		Modules: &["CertificateRow"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P33,

		Modules: &["ConformanceCheck", "ConformanceRow"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P34,

		Modules: &["SystemDescriptorRow"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P35,

		Modules: &["EquivalenceRow"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P36,

		Modules: &["EvidenceRow"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P37,

		Modules: &["RealizeRow", "SolveRow", "VerifyFixedPointRow"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P38,

		Modules: &["ParityObligation", "ParityRow"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P39,

		Modules: &["RealizationRow"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P40,

		Modules: &["SelfSolutionRegisterRow"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P41,

		Modules: &["ExactnessReportRow"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P42,

		Modules: &["SystemRow"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P43,

		Modules: &["RequiredContainer", "ScopeRow"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P44,

		Modules: &["FixedPointRow"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P45,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P46,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
];
