//! # Carrier::Ontology::Migration::Manifest: sharded static migration manifest
//!
//! ## Contract
//!
//! - One static shard per owner (`CommonCore`, `Common`, `CarrierCore`,
//!   `Substrate`, `Maintain`, `Rest`, `Mountain`, `Elements`, `TypeScript`,
//!   `Generated`); `SHARDS` aggregates them in deterministic order. Each shard
//!   carries either its legacy authored rows (`ENTRIES`, `ShardRows::Legacy`)
//!   before its Manifest data batch migrates them or its curated rows
//!   (`CURATED`, `ShardRows::Curated`) afterwards. Shard row counts derive from
//!   the rows (`ShardRow::Struct::Len`, `Manifest::Len`); shard headers carry
//!   no hand-maintained counts.
//! - `CANONICAL_TARGETS` lists canonical target names not declared in the
//!   scanned inventory (macro-generated kinds, new Ontology/Migration types,
//!   relation markers).
//! - `Curated()` chains migrated `CURATED` rows directly and projects the
//!   still-legacy shards through `CuratedEntry::Struct::From_Legacy`; `Iter` and
//!   `Entries` remain legacy-only views over the unmigrated shards until the
//!   remaining data batches land and task-168/170 retire the legacy wing.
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
	/// The rows one shard currently owns.
	#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
	pub enum ShardRows {
		/// Legacy authored rows of a shard whose data batch has not landed yet.
		Legacy(&'static [super::super::Entry::MigrationEntry::Struct]),

		/// Curated rows of a shard whose data batch migrated it.
		Curated(&'static [super::super::CuratedEntry::Struct]),
	}

	impl ShardRows {
		/// Row count of this shard form.
		pub fn Len(&self) -> usize {
			match self {
				Self::Legacy(Rows) => Rows.len(),

				Self::Curated(Rows) => Rows.len(),
			}
		}
	}

	/// One manifest shard descriptor.
	#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
	pub struct Struct {
		/// Stable shard id.
		pub ID: &'static str,

		/// Owning owner label.
		pub Owner: &'static str,

		/// Static rows of the shard in its current form.
		pub Entries: ShardRows,
	}

	impl Struct {
		/// Row count derived from the shard's static rows.
		pub fn Len(&self) -> usize { self.Entries.Len() }
	}
}

/// Every manifest shard in deterministic order.
pub static SHARDS: &[ShardRow::Struct] = &[
	ShardRow::Struct {
		ID: "CommonCore",

		Owner: "Element/Common (core Notice/Surface/Ontology + TS Container/Ontology projections)",

		Entries: ShardRow::ShardRows::Curated(CommonCore::CURATED),
	},
	ShardRow::Struct {
		ID: "Common",

		Owner: "Element/Common (domain contracts and DTOs)",

		Entries: ShardRow::ShardRows::Curated(Common::CURATED),
	},
	ShardRow::Struct {
		ID: "CarrierCore",

		Owner: "Substrate/Carrier (Container/Carrier/Ontology core)",

		Entries: ShardRow::ShardRows::Curated(CarrierCore::CURATED),
	},
	ShardRow::Struct {
		ID: "Substrate",

		Owner: "Substrate (Hosted/Reactor/Store/Tabular/Fact and other Substrates)",

		Entries: ShardRow::ShardRows::Legacy(Substrate::ENTRIES),
	},
	ShardRow::Struct {
		ID: "Maintain",

		Owner: "Element/Maintain",

		Entries: ShardRow::ShardRows::Legacy(Maintain::ENTRIES),
	},
	ShardRow::Struct {
		ID: "Rest",

		Owner: "Element/Rest",

		Entries: ShardRow::ShardRows::Curated(Rest::CURATED),
	},
	ShardRow::Struct {
		ID: "Mountain",

		Owner: "Element/Mountain",

		Entries: ShardRow::ShardRows::Legacy(Mountain::ENTRIES),
	},
	ShardRow::Struct {
		ID: "Elements",

		Owner: "Elements (Air/Cocoon/Grove/Sky/Vine/Water/Wind/Worker/Cache/Echo/Exchange/Mist/SideCar) + TelemetryStack/ConsoleViewer",

		Entries: ShardRow::ShardRows::Curated(Elements::CURATED),
	},
	ShardRow::Struct {
		ID: "TypeScript",

		Owner: "TypeScript/JavaScript declarations outside the core projections",

		Entries: ShardRow::ShardRows::Curated(TypeScript::CURATED),
	},
	ShardRow::Struct {
		ID: "Generated",

		Owner: "Generated Rust projections (Maintain Codegen / build-generated)",

		Entries: ShardRow::ShardRows::Curated(Generated::CURATED),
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

/// Empty legacy row slice for migrated shards in the `Iter` view.
static EMPTY_LEGACY: &[super::Entry::MigrationEntry::Struct] = &[];

/// Lazily iterates the legacy authored rows of the unmigrated shards in shard
/// order; migrated shards yield nothing until task-168/170 retire this view.
pub fn Iter()
-> impl Iterator<Item = &'static super::Entry::MigrationEntry::Struct> {
	SHARDS.iter().flat_map(|Shard| match Shard.Entries {
		ShardRow::ShardRows::Legacy(Rows) => Rows.iter(),

		ShardRow::ShardRows::Curated(_) => EMPTY_LEGACY.iter(),
	})
}

/// Collects the legacy authored rows of the unmigrated shards in shard order.
pub fn Entries() -> Vec<super::Entry::MigrationEntry::Struct> {
	Iter().copied().collect()
}

/// Curated rows of every shard in shard order: migrated shards read their
/// `CURATED` rows directly; unmigrated shards project their legacy rows through
/// `CuratedEntry::Struct::From_Legacy` until their data batch lands.
pub fn Curated() -> Vec<super::CuratedEntry::Struct> {
	let mut Rows: Vec<super::CuratedEntry::Struct> = Vec::new();

	for Shard in SHARDS {
		match Shard.Entries {
			ShardRow::ShardRows::Legacy(Entries) => Rows.extend(
				Entries
					.iter()
					.map(super::CuratedEntry::Struct::From_Legacy),
			),

			ShardRow::ShardRows::Curated(Entries) => {
				Rows.extend(Entries.iter().copied())
			},
		}
	}

	Rows
}

/// Number of manifest rows across every shard in either form.
pub fn Len() -> usize {
	SHARDS.iter().map(|Shard| Shard.Len()).sum()
}

/// Whether one name resolves to a manifest type or a canonical target.
pub fn Resolves(Name: &str) -> bool {
	CANONICAL_TARGETS.contains(&Name)
		|| SHARDS.iter().any(|Shard| match Shard.Entries {
			ShardRow::ShardRows::Legacy(Entries) => Entries
				.iter()
				.any(|Each| Each.Old_Name() == Name || Each.CanonicalName == Name),

			ShardRow::ShardRows::Curated(Entries) => Entries
				.iter()
				.any(|Each| Each.Old_Name() == Name || Each.CanonicalName == Name),
		})
}
