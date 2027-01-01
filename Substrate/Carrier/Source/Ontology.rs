//! # Carrier::Ontology: the Canonical Type Ontology metadata/classification layer
//!
//! ## Contract
//!
//! - Ontology is metadata/classification INSIDE the Container/Carrier algebra,
//!   not a parallel architecture: `TypeDescriptor`/`UniversalType` are
//!   `Container<...Kind>` rows, `TypeLink<R>` is `Link<R>`, relations are
//!   `TypeRelation` markers, `TypeRegistry` is one typed view over descriptors,
//!   `TypeGraph` is the Notice/Link graph, `TypeSchema` is the `Kind` schema
//!   and `TypeInstance` is a `Container<Subject>` instance.
//! - `Container<Subject: Kind>` is the universal row/constructor and the
//!   Structure-family role; `Notice<Subject: Kind> = Container<Subject: Kind>`
//!   is the Item/communication alias and the Information-family role.
//!   Classification composes multiple families/roles/capabilities; there is no
//!   inheritance tree.
//! - Typed slots/Facets/`Link<R>`/typed collections only; no `HashMap<String,
//!   String>` and no legacy compatibility homes. Canonical acronym casing:
//!   `TypeID`, `FamilyID`.
//! - Re-exported by the Carrier crate root and by
//!   `Common::Ontology`/`Common::Notice`; Store, Tabular, Fact, Rest, Maintain
//!   and Elements share this one owner.
//!
//! ## Limits
//!
//! - Metadata/classification only; persistence lives in Store::Derived,
//!   generation in Maintain codegen, migration classification in the typed
//!   migration manifest.

pub mod Prelude;

pub mod Identity;

pub mod Classification;

pub mod Capabilities;

pub mod Descriptor;

pub mod Framework;

pub mod Relations;

pub mod Instances;

pub mod Registry;

pub mod Seed;

pub mod KindSeed;

pub mod UniversalType;

pub mod Validation;

/// Typed nomenclature classification and migration manifest (task-42):
/// MigrationStatus, CompatibilityRequirement, DeclarationKind,
/// MigrationEntryRow and MigrationRegistry.
pub mod Migration;

/// System as an exact solution of itself:
/// System/SystemDescriptor/Realization/Solve/Realize/ VerifyFixedPoint/
/// FixedPoint/Equivalence/Parity/Conformance/Certificate/Evidence/Scope/
/// SelfSolutionRegister rows, canonical seed, laws and exactness measurement
/// (task-70).
pub mod SelfSolution;

pub use SelfSolution::*;

pub use Identity::{FamilyID, TypeID, TypeName};

pub use Classification::{MetaType, TypeCategory, TypeFamily, TypeRole};

pub use Capabilities::{Capability, CapabilityProfile};

pub use Descriptor::{

	FieldDescriptor,

	Slot,

	SlotDescriptor,

	TypeDescriptor,

	TypeDescriptorKind,

	TypeDescriptorRow,

	TypeField,
};

pub use Framework::{

	FrameworkDescriptor,

	FrameworkDescriptorKind,

	FrameworkDescriptorRow,

	FrameworkStatus,

	Seed_Descriptors as Seed_Framework_Descriptors,

	Validate_Register as Validate_Framework_Register,
};

pub use Relations::{

	TypeEdge,

	TypeLink,

	TypeLinkRow,

	TypeRelation,

	TypeRelationRow,
};

pub use Instances::{TypeInstance, TypeInstanceID, TypeSchema, TypeSchemaRow};

pub use Registry::{

	TypeGraph,

	TypeGraphKind,

	TypeGraphRow,

	TypeRegistry,

	TypeRegistryKind,

	TypeRegistryRow,
};

pub use Seed::{

	Aliases_Of,

	Builtin_Descriptors,

	Builtin_Graph,

	Builtin_Registry,

	Profile_Of,
};

pub use KindSeed::{

	Descriptor_Of,

	Kind_Descriptors,

	Kind_Markers,

	KindMarkerRow,

	Validate_Kind_Completeness,
};

pub use UniversalType::{UniversalTypeKind, UniversalTypeRow};

pub use Migration::{

	CompatibilityRequirement,

	DeclarationKind,

	FieldChange,

	FieldTransitionRow,

	MigrationClassification,

	MigrationEntry,

	MigrationEntryRow,

	MigrationRegistry,

	MigrationStatus,
};
