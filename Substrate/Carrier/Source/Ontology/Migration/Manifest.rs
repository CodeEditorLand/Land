//! # Carrier::Ontology::Migration::Manifest: sharded static migration manifest
//!
//! ## Contract
//!
//! - One static shard per owner (`CommonCore`, `Common`, `CarrierCore`,
//!   `Substrate`, `Maintain`, `Rest`, `Mountain`, `Elements`, `TypeScript`,
//!   `Generated`); `SHARDS` aggregates them in deterministic order and
//!   `Iter`/`Entries` are zero-allocation/lazy views over the rows. Shard row
//!   counts derive from the rows (`ShardRow::Struct::Len`, `Manifest::Len`);
//!   shard headers carry no hand-maintained counts.
//! - `CANONICAL_TARGETS` lists canonical target names not declared in the
//!   scanned inventory (macro-generated kinds, new Ontology/Migration types,
//!   relation markers).
//! - `SHARDS` holds the transitional legacy shard rows while the Manifest data
//!   batches migrate to `CuratedEntry::Struct`; `Curated()` projects them for
//!   the curated/inventory APIs.
//!
//! ## Limits
//!
//! - Data only; classification groups live in `Classification::GROUPS`,
//!   validation in `Validation`.

pub mod CommonCore;

pub mod Common;

pub mod CarrierCore;

pub mod Substrate;

pub mod Maintain;

pub mod Rest;

pub mod Mountain;

pub mod Elements;

pub mod TypeScript;

pub mod Generated;

/// One manifest shard row.
pub mod ShardRow {
	/// One manifest shard descriptor.
	#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
	pub struct Struct {
		/// Stable shard id.
		pub ID: &'static str,

		/// Owning owner label.
		pub Owner: &'static str,

		/// Static rows of the shard.
		pub Entries: &'static [super::super::Entry::MigrationEntry::Struct],
	}

	impl Struct {
		/// Row count derived from the shard's static rows.
		pub fn Len(&self) -> usize { self.Entries.len() }
	}
}

/// Every manifest shard in deterministic order.
pub static SHARDS: &[ShardRow::Struct] = &[
	ShardRow::Struct {
		ID: "CommonCore",

		Owner: "Element/Common (core Notice/Surface/Ontology + TS Container/Ontology projections)",

		Entries: CommonCore::ENTRIES,
	},
	ShardRow::Struct {
		ID: "Common",

		Owner: "Element/Common (domain contracts and DTOs)",

		Entries: Common::ENTRIES,
	},
	ShardRow::Struct {
		ID: "CarrierCore",

		Owner: "Substrate/Carrier (Container/Carrier/Ontology core)",

		Entries: CarrierCore::ENTRIES,
	},
	ShardRow::Struct {
		ID: "Substrate",

		Owner: "Substrate (Hosted/Reactor/Store/Tabular/Fact and other Substrates)",

		Entries: Substrate::ENTRIES,
	},
	ShardRow::Struct {
		ID: "Maintain",

		Owner: "Element/Maintain",

		Entries: Maintain::ENTRIES,
	},
	ShardRow::Struct {
		ID: "Rest",

		Owner: "Element/Rest",

		Entries: Rest::ENTRIES,
	},
	ShardRow::Struct {
		ID: "Mountain",

		Owner: "Element/Mountain",

		Entries: Mountain::ENTRIES,
	},
	ShardRow::Struct {
		ID: "Elements",

		Owner: "Elements (Air/Cocoon/Grove/Sky/Vine/Water/Wind/Worker/Cache/Echo/Exchange/Mist/SideCar) + TelemetryStack/ConsoleViewer",

		Entries: Elements::ENTRIES,
	},
	ShardRow::Struct {
		ID: "TypeScript",

		Owner: "TypeScript/JavaScript declarations outside the core projections",

		Entries: TypeScript::ENTRIES,
	},
	ShardRow::Struct {
		ID: "Generated",

		Owner: "Generated Rust projections (Maintain Codegen / build-generated)",

		Entries: Generated::ENTRIES,
	},
];

/// Canonical target names not declared in the scanned inventory.
pub static CANONICAL_TARGETS: &[&str] = &[
	"KnowledgeKind",
	"ProcessKind",
	"TypeShapeKind",
	"SurfaceDescriptor",
	"FacadeKind",
	"ContainerKind",
	"UniverseSubject",
	"PlaceholderKind",
	"TypeDescriptorKind",
	"TypeRegistryKind",
	"TypeGraphKind",
	"UniversalTypeKind",
	"FunctionalityFamily",
	"TypeDescriptor",
	"TypeRegistry",
	"TypeGraph",
	"TypeSchema",
	"TypeInstance",
	"TypeField",
	"TypeLink",
	"TypeRelation",
	"TypeFamily",
	"TypeCategory",
	"MetaType",
	"TypeRole",
	"Capability",
	"UniversalType",
	"TypeID",
	"FamilyID",
	"TypeName",
	"System",
	"SystemDescriptor",
	"Realization",
	"Projection",
	"FixedPoint",
	"Equivalence",
	"Parity",
	"Conformance",
	"Certificate",
	"Evidence",
	"Scope",
	"MigrationStatus",
	"CompatibilityRequirement",
	"DeclarationKind",
	"DeclarationOrigin",
	"FieldChange",
	"FieldTransitionRow",
	"MigrationEntry",
	"MigrationEntryRow",
	"MigrationClassification",
	"MigrationRegistry",
	"MigrationSummary",
	"ModuleFileRow",
	"ShardRow",
	"Container",
	"Notice",
	"Row",
	"Item",
	"Link",
	"Edge",
	"Facet",
	"Facets",
	"Channel",
	"Placeholder",
	"Carrier",
	"Sort",
	"Entity",
	"Atom",
	"Universe",
	"Nest",
	"ContainerCount",
	"ContainerWeight",
	"ContainerRatio",
	"ContainerMeasure",
	"ContainerDimension",
	"ContainerRef",
	"Kind",
	"FacetKind",
	"ChannelSubject",
	"SurfaceDescriptorRow",
	"SurfaceKind",
	"SurfacePatternKind",
	"SurfaceMeasurement",
	"GapRow",
	"EffectRow",
	"KnowledgeRow",
	"ProcessRow",
	"TypeShapeRow",
	"SchemaFields",
	"ContainerFields",
	"UniverseFields",
	"RuleFields",
	"OriginFields",
	"ContextFields",
	"LinkFields",
	"AbilityFields",
	"ViewFields",
	"StoreFields",
	"LayoutFields",
	"WireFields",
	"ShapeFields",
	"FieldDescriptor",
	"TypeEdge",
	"TypeInstanceID",
	"TypeSchemaRow",
	"LinkRow",
	"RelationRow",
	"RelationSubject",
	"RelationKind",
	"TypeRelationRow",
	"TypeDescriptorRow",
	"TypeRegistryRow",
	"TypeGraphRow",
	"UniversalTypeRow",
	"Contains",
	"PartOf",
	"Hosts",
	"Runs",
	"Supports",
	"Implements",
	"Provides",
	"Requires",
	"MapsTo",
	"Generates",
	"Checks",
	"Resolves",
	"RefersTo",
	"Issues",
	"Describes",
	"StoredIn",
	"Notifies",
	"IsA",
	"InstanceOf",
	"DerivedFrom",
	"EmanatesFrom",
	"TransformsInto",
	"DependsOn",
	"EquivalentTo",
	"Opposes",
	"References",
	"Owns",
	"Derives",
	"Encodes",
	"Routes",
	"Guards",
	"Verifies",
	"Projects",
	"Migrates",
	"Profiles",
	"Versions",
	"Measures",
];

/// Lazily iterates every manifest row in shard order.
pub fn Iter()
-> impl Iterator<Item = &'static super::Entry::MigrationEntry::Struct> {
	SHARDS.iter().flat_map(|Shard| Shard.Entries.iter())
}

/// Collects every manifest row in shard order.
pub fn Entries() -> Vec<super::Entry::MigrationEntry::Struct> {
	Iter().copied().collect()
}

/// Curated projection of the current authored rows; transitional conversion
/// from legacy shard rows until the Manifest data batches migrate them.
pub fn Curated() -> Vec<super::CuratedEntry::Struct> {
	Iter()
		.map(|Entry| super::CuratedEntry::Struct::From_Legacy(Entry))
		.collect()
}

/// Number of manifest rows across every shard.
pub fn Len() -> usize { Iter().count() }

/// Whether one name resolves to a manifest type or a canonical target.
pub fn Resolves(Name: &str) -> bool {
	CANONICAL_TARGETS.contains(&Name)
		|| Iter()
			.any(|Each| Each.Old_Name() == Name || Each.CanonicalName == Name)
}
