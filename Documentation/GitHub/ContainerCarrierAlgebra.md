# Container / Carrier Algebra and Canonical Type Ontology

This page is the architecture reference for Land's canonical type system: the
**Container / Carrier Algebra** and the **Canonical Type Ontology** layer that
classifies types inside it. Every first-party row, relation, facet, channel,
placeholder and measurement is expressed through this one schema. The theory is
maintained in the operator profile (`CONTAINER_ALGEBRA.md`); this page records
the Land architecture, ownership and conversion rules that implement it.

Related: [Architecture][ArchitectureDoc], [Rust
Infrastructure][RustInfrastructureDoc], and [Shared primitives ownership
map][SharedPrimitivesDoc].

## Core primitives

| Primitive                         | Meaning                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                           |
| --------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Carrier<S: Sort>`                | Typed semantic carrier family: the underlying typed set for each sort `S`. `Sort` indexes carriers: Schema, Value, Entity, Ref, Graph, Quantity, Operation, Effect, Process, Universe.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            |
| `Carrier<EntitySort> = Entity`    | The universal typed carrier: `Container/Notice \| Link \| Facet \| Channel \| Placeholder \| Atom`. `Carrier` itself is the typed set, not a Container.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                           |
| `Container<Subject: Kind>`        | The universal record/container constructor and row; `Subject: Kind` is its schema and binds the typed slots.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                      |
| `Notice<Subject: Kind>`           | Alias and role of `Container<Subject: Kind>`: the same value is an Item in a parent Container (Notice/Item view) and a Container of its slots/facets/links/members (Container view).                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                              |
| `Row<Subject>` / `Item<Subject>`  | `Container<Subject>`: the canonical generic row and Item aliases. `Container` carries the typed slots `NoticeID`, `Body`, `Status`, `Authority`, `Rule`, `Origin`, `Measure`, `Context`, `Link`, `Ability`, `View`, `Store`, `Layout`, `Wire`, `Shape`, `Channel` and `Facets` through 18 slot generics; `Kind` binds the slot types and the body validator.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                      |
| `Kind`                            | The schema of a subject; binds the typed slots `Body`, `Status`, `Authority`, `Rule`, `Origin`, `Measure`, `Context`, `Channel`, `Link`, `Ability`, `View`, `Store`, `Layout`, `Wire`, `Shape`, `Facets` and `Name`.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                              |
| `Link<R>` / `Edge<R>`             | `Container<RelationSubject<R>>`: a relation row that is itself a Container/Entity with status, provenance, facets and channel. `Link<R>::New(From, To, Label)` builds one; `RelationRow { From, To, Relation: RelationKind::Enum, Label }` is the canonical relation row (`LinkRow`/`TypeLinkRow` are retired names); `LinkFields { Source, Target, Relation, Label, Part_Of, Contains, Role, Cardinality, Order, Weight }`. The closed `RelationKind::Enum` and `Relation` trait markers are `Owns`, `Derives`, `Encodes`, `Routes`, `Guards`, `Verifies`, `Projects`, `Implements`, `Contains`, `Migrates`, `Profiles`, `Versions`, `Measures`, `Hosts`, `Runs`, `Supports`, `PartOf`, `Provides`, `Requires`, `MapsTo`, `Generates`, `Checks`, `Resolves`, `RefersTo`, `Issues`, `Describes`, `StoredIn`, `Notifies`, `IsA`, `InstanceOf`, `DerivedFrom`, `EmanatesFrom`, `TransformsInto`, `DependsOn`, `EquivalentTo`, `Opposes`, `References`. The generic link Kind marker is `RelationSubject<R>` (the old `RelationKind<R>` generic was renamed to avoid the closed-enum namespace collision). Realized links resolve to existing `NoticeID`/`EntityID`; no null target. |
| `Facet` / `Facets`                | `Facet = Container<FacetKind>`; canonical `FacetRow::Struct { ID, Facet: NoticeFacet::Enum, Subject, Name, Value, Source, Provenance, Weight }`; `Facets` is a typed collection keyed by the closed `NoticeFacet` enum. One canonical facet model.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                |
| `Channel`                         | Core transport model: `Channel`, `NoticeChannelRoute`, `NoticeChannelDelivery`, `ChannelKind`; re-exported through `Common::Notice` and domain views such as `Surface::Channel`.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                  |
| `Placeholder`                     | `Placeholder<Container = ContainerRef, Notice = EntityID> = Container<PlaceholderKind<Container, Notice>>`: typed hole for an expected unresolved Entity. `PlaceholderFields::Struct { Slot, Expected, ExpectedContainer, State: PlaceholderState, Resolution, Fallback, Required, Cardinality, Constraints, Origin, Provenance }`; methods `Is_Unresolved`/`Is_Resolved`/`Is_Missing_Or_Stub`/`Container_Count`/`Resolve`/`Mark_Missing`. States: Reserved, Planned, Missing, Stub, Unresolved, Deferred, FallbackOnly, Resolved with `ALL`/`As_Str`/`From_Str`. A Placeholder is countable as `1 C`, is not a Link, and gates count unresolved placeholders as Missing/Stub.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                    |
| `Atom`                            | Minimal Entity/Container with no required child Containers. Primitive value atoms (Value, Literal, Data, Bytes, Text, Number, Bool, Null, Tuple, List, Map, Set, Option, Result, Either) are slot payload types, not Container rows unless wrapped by a first-party Kind.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                         |
| `Universe`                        | `Carrier<UniverseSort>` / `Container<UniverseSubject>` root algebra; holds the carrier family `{ Carrier<s> }`, Graph, Schema, Mechanisms, Connectors, Projections, Boundaries, Store; excludes itself from its member set.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       |
| `Term<EntitySort>`                | Syntax: `Record(Container) \| Rel(Link) \| Decoration(Facet/Channel) \| Hole(Placeholder) \| Atom(...)`; interpretation maps `Term` to `Carrier`. For the free algebra, Term and Carrier coincide up to isomorphism.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                              |
| `Carrier<S: Sort>` / `Sort`       | `Carrier<S: Sort> { Value: S::Value }`; `Sort { Name, Level, Value }`; `SortKind::Enum` with markers `SchemaSort`, `ValueSort`, `EntitySort`, `RefSort`, `GraphSort`, `QuantitySort`, `OperationSort`, `EffectSort`, `ProcessSort`, `UniverseSort`.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               |
| `Entity<Row = Nest>`              | Carrier entity enum variants `Container(Row)`, `Link(RelationRow)`, `Facet(Facet)`, `Channel(Channel)`, `Placeholder(Placeholder)`, `Atom(Atom)`; `EntityKind::Enum`, `EntityCarrier = Carrier<EntitySort>`. `Atom` variants: Value, Literal, Data, Bytes, Text, Number, Bool, Null, Tuple, List, Map, Set, Option, Result, Either.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               |
| `Universe` / `Nest`               | `Universe = Container<UniverseSubject>` with `UniverseFields::Struct { CarrierSorts, Graph, Schema, Mechanisms, Connectors, Projections, Boundaries, Store, Members }` and `Validate_Membership`/`Excludes_Self`/`Sort_Count`; `Nest = Container<ContainerKind>` with `ContainerFields { Kind, Label }` (`ContainerBody` retired).                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                |
| `ContainerRef` / `ContainerGraph` | `ContainerRef::Resolved(EntityID, TypeTag)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        | Inline(Atom) | Pending(PlaceholderID)`; `ContainerGraph { Containers: Vec<ContainerRef>, Links: Vec<RelationRow> }`with`New`/`Members_Of`/`Children_Of`/`Is_Acyclic`/`Validate`/`Len`/`Is_Empty`; `Members { Parent, Rows }`with`Of(Parent, &[RelationRow])`/`Len`/`Is_Empty`/`Contains`/`Validate` (`Children`folded into`Members`); `NodeKind::Enum` closed. |
| Macros                            | `Carrier::Define_Container_Kind!` defines a Kind over Container slots; `Common::Define_Notice_Kind!` defines a Common domain subject Kind over the same row.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                      |

Closed domain enums are typed: `NoticeStatus`, `NoticeFacet`, `ChannelKind`,
relation markers, `PlaceholderState`, `ContainerDimension`. `Slot` is a
type-level position/role on `Kind` and a field on `Container`; no runtime `Slot`
type exists unless generated reflection metadata genuinely needs one.

## Nesting and graph

- `Container` is the most nestable type: a Container can contain Containers of
  any Kind, including itself, to unbounded depth.
  `Nest = Container<ContainerKind>`.
- `ContainerRef = Resolved(EntityID, TypeTag) | Inline(Atom) | Pending(PlaceholderID)`.
- Logical nesting is rows plus `Contains`/`PartOf` Links. `Children`/`Members`
  is an indexed view over those Links; there is no parallel child-list model.
  `Contains`/`PartOf` are acyclic (well-founded); cycles only run through
  explicit non-containment relations.
- `Graph = (Set<ContainerRef>, Set<LinkRef>, acyclic Contains/PartOf, indexed views)`;
  Members/Children, closure, impact and coverage are derived.
- Every first-party concept with identity, status, provenance and relations is a
  `Container<XSubject>`. Mechanisms and operations (Queue, Lane, Scheduler,
  Cache, Store, Validator, Gate, Generator, Projector, Resolver, Cursor, Router,
  Dispatcher) are shared operational primitives around Containers unless
  explicitly modeled as Container rows with Hosted-owned runtime state.

## Measurement algebra

`Container` is the single unit of measurement: **1 Container = 1 C**. All
quantities are Container-typed:

- `ContainerUnit` (symbol `C`, `One`, const `C`), `ContainerCount(u64)`,
  `ContainerWeight(u64)`, `ContainerQuantity<Dimension>` (default
  `CountDimension`), `ContainerDimension::Enum` (closed: Count, Weight,
  Coverage, Fulfillment, Impact, Progress, Capacity, Budget, Quota, Cost, Score,
  Rate, Span, Delta), `ContainerRatio { Numerator, Denominator }`,
  `ContainerRate`, `ContainerScore`, `ContainerMeasure` (Measure slot payload),
  `ContainerRange`/`ContainerSpan`/`ContainerWindow`, `ContainerDelta`/
  `ContainerDiff`/`ContainerChangeSet`, `ContainerSample`/`ContainerSeries`/
  `ContainerHistogram`/`ContainerDistribution`.
- Coverage = Covered Containers / Required Containers; Fulfillment = Fulfilled
  Containers / Required Containers; Progress = Done Containers / Total
  Containers; Impact = Affected Containers; Capacity = Container slots/entries;
  Budget/Quota = ContainerCount allowances; Cost =
  ContainerCount/ContainerWeight; Weight = sum of ContainerWeight; Score =
  weighted ratio; Span = ContainerRange; Delta = added/removed/changed
  Containers.
- Measurement concepts with identity, status and provenance are Container rows:
  `ContainerMeasurement`, `ContainerCoverage`, `ContainerFulfillment`,
  `ContainerImpact`, `ContainerProgress`, `ContainerCapacity`,
  `ContainerBudget`, `ContainerQuota`, `ContainerCost`, `ContainerScoreRow`,
  `ContainerMetric`, `ContainerRateRow`, `ContainerReport`,
  `ContainerCoverageReport`, `ContainerFulfillmentReport`,
  `ContainerImpactReport`, `ContainerScoreboard`, `ContainerLedger`,
  `ContainerJournal`, `ContainerSnapshot`, `ContainerBaseline`,
  `ContainerRatchet`, `ContainerInstrument`, `ContainerCounter`,
  `ContainerGauge`, `ContainerMeter`, `ContainerProbe`, `ContainerTask`,
  `ContainerJob`, `ContainerBatch`, `ContainerWave`, `ContainerPlan`,
  `ContainerStage`, `ContainerStep`, `ContainerCheck`, `ContainerGate`,
  `ContainerTest`, `ContainerFixture`, `ContainerScenario`,
  `ContainerCertificate`, `ContainerEvidence`, `ContainerFinding`,
  `ContainerDiagnostic`, `ContainerSet`/`List`/`Map`/`Table`/`Queue`/`Store`/
  `Index`/`Cache`/`Registry`/`Pipeline`/`Channel`/`Route`/`Delivery`/`Facet`/
  `Link`/`Slot`/`Cell`/`Entry`/`Member`/`Child`/`Parent`/`Root`.
- Measurement laws: single unit; `1 C` atom; recursion; closed dimensions; typed
  algebra (count, weight and ratio are distinct and never mixed without
  conversion); no double counting; Universe membership excludes the root; gates
  reject ad-hoc counters and non-Container metrics.

## Algebra laws (stratified typed graph algebra)

| Law | Guarantee                                                                                                                                                                                                            |
| --- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| L1  | Typed schema: every row carries its `Kind` schema.                                                                                                                                                                   |
| L2  | `EntityID`/`NoticeID` uniqueness and reference integrity.                                                                                                                                                            |
| L3  | Stratification and well-founded containment.                                                                                                                                                                         |
| L4  | Acyclic `Contains`/`PartOf`.                                                                                                                                                                                         |
| L5  | Slot/facet exclusivity: one owner per concept.                                                                                                                                                                       |
| L6  | Minimal atom basis: no synonym atoms.                                                                                                                                                                                |
| L7  | Absence law: `Option<Value>` for optional value fields; `Placeholder<Entity>` for an expected unresolved Entity; `Status` Missing/Stub for existing rows; links resolve to existing `EntityID`, never a null target. |
| L8  | Measurement dimension/unit laws and disjoint-set additivity.                                                                                                                                                         |
| L9  | Single graph source: `Members` is derived from `Contains` links.                                                                                                                                                     |
| L10 | Projection functoriality.                                                                                                                                                                                            |
| L11 | Operations and effects are separate from the Entity algebra.                                                                                                                                                         |
| L12 | No parallel roots (Surface) and no erased `Any`/JSON bag.                                                                                                                                                            |
| L13 | Composition associativity and identity links.                                                                                                                                                                        |
| L14 | Coverage monotonicity and fulfillment definitions.                                                                                                                                                                   |

## Canonical Type Ontology layer

The Canonical Type Ontology is a metadata and classification layer **inside**
the Container/Carrier algebra, not a parallel architecture. Its descriptors are
Container rows; its relations are `Link<R>` rows; its registries are
Container/Registry views over those rows.

| Ontology type                            | Canonical form                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                         |
| ---------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `TypeDescriptor`                         | `TypeDescriptor = Container<TypeDescriptorKind>` in `Carrier<SchemaSort>`/`Carrier<EntitySort>` with `TypeID` (alias `NoticeID`), `TypeName`, `TypeFamily`/`TypeCategory`/`MetaType`, parents/relations via `Link<R>`/`TypeRelation`, fields via `TypeField`/`SlotDescriptor`/`FieldDescriptor`/`Slot::Enum`, and typed facets/slots; `TypeDescriptorKind`, `TypeDescriptorRow::Struct`, `FamilyID`. No stringly `HashMap<String, String>` properties.                                                                                                                                                 |
| `TypeRegistry`                           | Container/Registry view over `TypeDescriptor` rows (`TypeRegistryKind`, `TypeRegistryRow`); one canonical registry owner.                                                                                                                                                                                                                                                                                                                                                                                                                                                                              |
| `TypeGraph`                              | The Notice/Link graph over type descriptors (`TypeGraphKind`, `TypeGraphRow`); `Is_Acyclic` validates the graph.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       |
| `TypeRelation`                           | `Link<R>` relation markers: `IsA`, `InstanceOf`, `DerivedFrom`, `EmanatesFrom`, `Contains`, `PartOf`, `TransformsInto`, `DependsOn`, `EquivalentTo`, `Opposes`, `References`, `RefersTo`, `Issues`, `Describes`, `StoredIn`, `Notifies` plus the existing `Contains`/`PartOf`/`Hosts`/`Runs`/`Supports`/`Implements`/`Provides`/`Requires`/`MapsTo`/`Generates`/`Checks`/`Resolves` markers.                                                                                                                                                                                                           |
| `TypeSchema`                             | `Kind`/Schema of a type; its typed row is `SchemaFields` (`TypeSchemaRow` retired).                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                    |
| `TypeInstance`                           | Entity/Container instance of a `TypeSchema` (identity is `TypeID`; `TypeInstanceID` retired).                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                          |
| `TypeField` / `TypeLink`                 | Typed field descriptors (`TypeField`/`SlotDescriptor`; `FieldDescriptor` retired) and typed link descriptors (`TypeLink<R> = Link<R>`; `TypeEdge<R>` and `TypeLinkRow` retired, relation row is `RelationRow`).                                                                                                                                                                                                                                                                                                                                                                                        |
| `TypeFamily`, `TypeCategory`, `MetaType` | Closed enums or descriptor rows. `MetaType` domains: Entity, Process, State, Event, Relation, Property, Structure, Function, Constraint, Modality, Information, Semantic, Cognitive.                                                                                                                                                                                                                                                                                                                                                                                                                   |
| `TypeRole`                               | Closed enum: Container, Contained, Origin, Manifestation, Observer, Communicator, Recipient, Actor, Subject.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                           |
| `Capability`                             | Closed enum: Contain, Store, Organize, Notify, Announce, Transform, Separate, Generate, Observe, Reference.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            |
| `UniversalType`                          | `Container<UniversalTypeKind>` (`UniversalTypeRow`) holding descriptor, roles and capabilities via typed slots/facets; `CapabilityProfile::Struct`; not a parallel root. Validation lives in `Validate_Descriptor_Body`, `Validate_Descriptor`, `Validate_Registry_Body`, `Validate_Graph_Body`, `Validate_UniversalType_Body`, `Validate_Relation_Row`, `Validate_Field`, `Validate_Slot`, `Validate_Classification`, `Is_Acyclic`; Container/Notice roles and capabilities are `Container_Profile`/`Notice_Profile`/`Container_Roles`/`Notice_Roles`/`Container_Capabilities`/`Notice_Capabilities`. |

Families are classification, not inheritance: a type carries multiple families,
roles and capabilities through its descriptor and facets, and there is no
per-family inheritance tree. The two headline families are:

- **Structure family**: Container, Collection, Group, Aggregate, Composite,
  Namespace, Repository, Registry, Environment, Scope, Context, Domain,
  Enclosure, Storage, Partition, Boundary Container.
- **Information family**: Notice, Notification, Announcement, Alert, Warning,
  Advisory, Message, Bulletin, Declaration, Disclosure, Statement, Report,
  Reminder, Signal, Information Notice, System Notice, Status Notice, Legal
  Notice.

Container and Notice reconcile by role, not by a second root:
`Container<Subject: Kind>` is the universal row/constructor with the
Structure-family role; `Notice<Subject: Kind> = Container<Subject: Kind>` is the
Item/communication alias with the Information-family role. Relations between
them are `Link<R>` edges: Container **Contains** Notice; Notice **RefersTo**
Container; Container **Issues** Notice; Notice **Describes** Container; Notice
**StoredIn** Container; Notice **Notifies** Entity.

Classification and migration are recorded in one typed migration manifest owned
by the Ontology owner (descriptor rows, not stringly JSON or a parallel table)
with fields old name, canonical name, family, category, role/capability, old
path, new path, old/new fields, compatibility requirement, dependency, rationale
and status (`Unclassified`, `Reviewed`, `Mapped`, `Migrated`, `Deprecated`,
`Removed`). Semantic classification comes first, then incremental migration in
dependency order; there is no blanket lexical rename.

## Ownership and module organization

- **Domain-neutral core owner.** Generic `Carrier`/`Container`/`Sort`/`Entity`/
  `Kind`/`Link`/`Facet`/`Channel`/`Placeholder`/measurement primitives live in
  the `Substrate/Carrier` crate (package and library `Carrier`, root
  `Source/Library.rs`) so `Store`/`Tabular`/`Fact`, `Rest`, `Maintain` and
  `Common` share one owner. Substrate crates import `Carrier::X`;
  `Substrate/Store`, `Tabular` and `Fact` never depend on `Element/Common`.
- **Common canonical alias.** `Common::Notice` does `pub use Carrier::*;` and
  adds Common domain subjects and aliases (`SurfaceKind`, `TypeShapeKind`,
  `GapKind`, `ProcessKind`, `CompositionKind`, `KnowledgeKind`, `EffectKind`;
  live aliases `SurfaceDescriptor`, `TypeShape`, `Gap`,
  `Effect<Action, Result>`, `Process`, `Composition`, `Knowledge`). The 12
  Surface-shaped duplicate aliases (`Handler`, `Provider`, `State`,
  `ObjectHandle`, `Command`, `WebviewMessage`, `ExternalProtocol`, `Derivation`,
  `Local`, `Buffer`, `Catalog`, `Graph`) and their `*Kind` subjects were deleted
  as manifest group `NoticeDomainRemoved` (folded into `SurfaceKind` +
  `FunctionalityFamily`). Elements and Maintain import `Common::Notice::X`.
  `Surface` is at most a thin domain namespace/alias for `Notice<SurfaceKind>`
  (`Container<SurfaceKind>`); it is never a parallel root.
  `Common::Services::Surface` is the interface-facing service-contract module,
  not the framework. The transport policy enum
  `Common::Communication::Transport::Policy::Carrier` is renamed
  `TransportCarrier` to keep the Carrier family name unambiguous.
- **Ontology layer.** The Canonical Type Ontology lives in the domain-neutral
  core at `Substrate/Carrier/Source/Ontology.rs` +
  `Source/Ontology/{Identity, Classification,Capabilities,Descriptor,Relations,Instances,Registry, UniversalType,Validation}.rs`,
  exposed as `Carrier::Ontology`, `Carrier::*` and
  `Common::Ontology`/`Common::Notice::*`. The typed migration manifest lives at
  `Substrate/Carrier/Source/Ontology/Migration.rs` + `Migration/**`
  (`Manifest/*`, `Status.rs`, `Compatibility.rs`, `Entry.rs`,
  `Classification.rs`, `Registry.rs`, `Validation.rs`, `Test.rs`) with
  `MigrationStatus::Enum { Unclassified, Reviewed, Mapped, Migrated, Deprecated, Removed }`
  and
  `CompatibilityRequirement::Enum { Unchanged, CanonicalAlias, RenamePropagate, RegenerateProjection, DeleteSuperseded, PreserveExternal }`.
  The manifest row count, status/compatibility distribution and renamed name
  counts derive from the rows through `Migration::Manifest::Len`,
  `Migration::Registry::MigrationSummary::Struct::Of` and
  `Migration::Entry::MigrationEntry::Struct::Is_Renamed` (no copied counts);
  rows live across `Manifest/*` (`CommonCore`, `Common`, `CarrierCore`,
  `Substrate`, `Maintain`, `Rest`, `Mountain`, `Elements`, `TypeScript`,
  `Generated`) and `Modules/*`. Core canonical renames include
  `Notice`/`Row`/`Item` -> `Container`, `Edge` -> `Link`,
  `LinkRow`/`TypeLinkRow` -> `RelationRow`, `FieldDescriptor` -> `TypeField`,
  `TypeEdge` -> `TypeLink`, `TypeInstanceID` -> `TypeID`, `TypeSchemaRow` ->
  `SchemaFields`, `ContainerBody` -> `ContainerFields`, `Children` -> `Members`,
  `NoticeChannel` -> `Channel`, `ChannelKindValue`/`ChannelKindType` ->
  `ChannelKind`, `NoticePolicy` -> `RuleFields`,
  `Measure`/`NoticeMeasure`/`MeasureFields` -> `ContainerMeasure`,
  `Surface::Descriptor::Struct` -> `SurfaceDescriptorRow`, `Surface::Kind::Enum`
  -> `SurfaceKind`, `Surface::Pattern::Enum` -> `SurfacePatternKind`,
  `Surface::TypeShape::Parse::{Struct, Row}` -> `TypeShapeRow`,
  `Surface::Runtime::JsonCodec` -> `JSONCodec`, `Surface::Gap::Graph::Counts` ->
  `GapGraphCounts`, `Surface::Descriptor::Seed` -> `DescriptorSeed`; acronyms
  `NoticeID`/`EntityID`/`PlaceholderID`/`ContainerID`/`DTO`/`URI`/`PDF`/`MCP`/
  `JSON`, full words `Configuration`/`Argument`/`Function`/`Directory`/
  `Environment`/`Error`, and module-derived names for generic inner
  `Struct`/`Enum`/`Type`/`Trait`. External names (`XMLHttpRequest`,
  `ImportMetaEnv`) are preserved verbatim. There is no parallel ontology root or
  duplicate registry.
- **One owner per concept.** Aliases and projections derive from the one schema;
  no parallel tables, registries, caches or wrappers exist. Superseded copies
  (`NoticeCompat`, `NoticeEdge`, `NoticeNode`, `NoticeGap`, duplicate
  `TypeShape`/`State`/`Measurement`/`Pattern`/`Validate` primitives,
  `Surface::Graph`/`Schema`/`Closure`/`SurfaceTaxonomy`, `FacetDescriptor`,
  `Schema` trait/`Instance`/`Catalog`/`Knowledge`/`Buffer` duplicates,
  `Schema_Instance*`/`Role_Specialization*`/`Schema_Node*` macros) are deleted
  in the same change that migrates their consumers. Domain namespaces over the
  one schema stay: `Surface::TypeShape` (`TypeShape/Description.rs`,
  `TypeShape/Fact.rs`, `DescriptionCatalog`, `ShapeFactCatalog`, `TypeShape`
  alias = `Common::Notice::TypeShape`), `Surface::Kind`, `Surface::Pattern`,
  `Surface::State`, `Surface::Validate` (with `Conform`),
  `Surface::Measurement`, `Surface::Descriptor`, `Surface::Gap` (with `Graph`),
  `Surface::Report`, `Surface::Project`, `Surface::Operation`,
  `Surface::Process`, `Surface::Knowledge`, `Surface::Effect`, `Surface::Facet`,
  `Surface::Channel`, `Surface::Mapping`. `NoticeBody`/`NoticeRow` were deleted
  (task-64); use `Row<SurfaceKind>`/`Container<SurfaceKind>` (the typed row body
  is `SurfaceDescriptorRow`). `NoticeSupport` stays as supporting views/traits
  over `Notice`.
- **Derived knowledge.** Facts, descriptors and projections live in typed
  `Target/Knowledge.redb` rows or `BTreeMap`/`bbtreemap` collections and typed
  Rust/TypeScript projections; JSON is only an external wire boundary. No
  maintained `.mjs`/`.js` generator or drift script is added. Store/Knowledge
  Carrier group families are `Container`, `ContainerChannel`, `ContainerRoute`,
  `ContainerDelivery`, `ContainerFacet`, `ContainerPlaceholder` and
  `ContainerMeasurement` (tables `KnowledgeContainer*`, projection names
  `containers`/`container_channels`/`container_routes`/`container_deliveries`/
  `container_facets`/`container_placeholders`/`container_measurements`), and the
  derived table formerly named `SurfaceDescriptor` is
  `Kind::DerivedKindEnum::Container` / `Table::Derived::Container` /
  `DerivedContainer` (`Land.Derived.Container/1`, codec tag 19 unchanged).
  Derived kinds include `SelfSolutionCertificate`
  (`DerivedSelfSolutionCertificate`, codec tag 21, schema tag
  `Land.Derived.SelfSolutionCertificate/1`, producer `Maintain.SelfSolution`),
  `AlembicFlow` (`DerivedAlembicFlow`, codec tag 22, schema tag
  `Land.Derived.AlembicFlow/2`, producer `Maintain.Codegen.Alembic`) and
  `AlembicBenchmarkReport` (`DerivedAlembicBenchmarkReport`, codec tag 23,
  schema tag `Land.Derived.AlembicBenchmarkReport/2`, producer
  `Maintain.Codegen.Alembic`), so `Derived::Kind::All` has 26 kinds. Family
  tables, metadata rows, derived metadata/digest rows, shard manifests and stage
  caches are canonical typed binary LTF1 via `Tabular::Record::Codec`
  (`Encode_Value`/`Decode_Value`) and `Store::Foundation::Metadata`; legacy JSON
  stays readable until rewritten, `Concept::Seal::Freeze::Value` is the plain
  `Set_Digest` string (no JSON quotes), and JSON is only the
  `Tabular::Record::JSON` external boundary. Existing `Knowledge.redb` family
  digests require republish/rehash for LTF1 parity.

## Framework models over the core

The canonical framework models live in `Substrate/Carrier/Source/`:

- `MeasureRowModel.rs` + `SchemaModel.rs`: measurement law algebra and
  constructors (`Validate_Measurement_Algebra`, `New_Coverage`/`Fulfillment`/
  `Impact`/`Progress`/`Capacity`/`Budget`/`Quota`/`Cost`/`Score_Row`/
  `Measurement`, `Ratio_Of`/`Percent_Of`, `ContainerMeasureErrorKind`/
  `ContainerMeasureError`);
  `MeasurementRowFields::Struct { Unit, Dimension, Count, Weight, Ratio, Used, Allowance, Score, Span, Delta }`;
  canonical rows `ContainerMeasurement`, `ContainerCoverage`,
  `ContainerFulfillment`, `ContainerImpact`, `ContainerProgress`,
  `ContainerCapacity`, `ContainerBudget`, `ContainerQuota`, `ContainerCost`,
  `ContainerScoreRow`.
- `LawModel.rs`: the closed law registry
  `LawFamily::Enum { Carrier, Graph, Nesting, Alembic }`, `LawKind::Enum` with
  36 closed laws: `C1`-`C6` (Carrier), `L1`-`L14` (Graph/Container), `N1`-`N8`
  (Nesting) and `A1`-`A8` (Alembic: semantic preservation, canonical
  restatement, reuse maximality, genetic-distance minimality and their
  companions), `LawFields::Struct { Law, Holds, Witness }`, `LawSubject`,
  `LawRow = Container<LawSubject>`, `LawViolation`,
  `Hold_Law`/`Violate_Law`/`Evaluate_Law`/`Evaluate_Law_Rows`/ `Law_Coverage` (a
  `ContainerCoverage`).
- `AlembicModel.rs`: the canonical Alembic owner:
  `AlembicFlow = Container<AlembicFlowSubject>`, `AlembicRegister`,
  `AlembicBenchmark`/`AlembicBenchmarkReport = Container<AlembicBenchmarkReportKind>`,
  `AlembicTransformation`, `Seed_Rows`/`Seed_Register`, and Alembic laws A1-A8.
  Benchmark units: Travel = reused realizations / possible contexts;
  GeneticDistance = divergent or duplicated concepts / total concepts; Reuse =
  flows with reuse links / flows; 1 flow = 1 C measured through
  `ContainerMeasure`/`ContainerRatio`. The three Kind markers
  (`AlembicFlowSubject`, `AlembicRegisterKind`, `AlembicBenchmarkReportKind`)
  are registered in `Ontology::KindSeed`; behavior contracts live in
  `Substrate/Carrier/Test/Alembic.rs` + `Test/Alembic/**`. Persistence:
  `Store::Derived::Alembic` (`Substrate/Store/Source/Derived/Alembic.rs`)
  projects the register into typed `AlembicFlow` (codec tag 22, table
  `DerivedAlembicFlow`) and `AlembicBenchmarkReport` (codec tag 23, table
  `DerivedAlembicBenchmarkReport`) rows through
  `Rows`/`Publish`/`Read`/`Read_Report`/`Flow_Row`/`Report_Row`/
  `Flow_From_Row`/`Report_From_Row`/`Register_From_Rows`/`Report_From_Rows`/
  `Encode_Relation`/`Decode_Relation`, and
  `Substrate/Store/Test/Derived/alembic_register_round_trip.rs` proves the
  publish/read round trip and laws. Generation:
  `CodegenFramework::AlembicRegister`
  (`Element/Maintain/CodegenFramework/Source/AlembicRegister.rs`) renders
  `Documentation/GitHub/AlembicRegister.md`,
  `Element/Common/TypeScript/Interface/Alembic.ts` and
  `Element/Common/TypeScript/Function/Alembic.ts`; the
  `Maintain.Codegen.Alembic` GeneratorRegistry row (verb `Alembic`, operation
  order 27, `CodegenCheck` gate) writes them and they are generated, never
  hand-edited. Enforcement: Maintain Validate validator `alembic-register`
  (Alembic laws A1-A8, benchmark validation/alignment, disjoint-set ratio
  additivity, measure/benchmark/report equality, single-owner scan and
  projection freshness) plus named Gate `AlembicRegisterCheck`; the closed law
  registry stays 36 laws (`C1`-`C6` + `L1`-`L14` + `N1`-`N8` + `A1`-`A8`).
- `ContractModel.rs`: closed-family and registry contract coverage:
  `Contract_Required_Laws`, `Closed_Family_Contract_Rows`,
  `Functionality_Contract_Rows`, `Contract_Law_Rows`, `Contract_Coverage`,
  `Contract_Law_Coverage`, `Assert_Contract_Coverage`; Maintain validator
  `functionality-registry` and derivation gate `FunctionalityRegistryCheck`
  enforce it.
- `TermModel.rs`: `Term` syntax (`Var`, `Record`, `Rel`, `Facet`, `Channel`,
  `Hole`, `Atom`, `Abs`, `Apply`, `Pair`, `Left`, `Right`, `Product`,
  `Coproduct`, `Quote`, `Reflect`, `Effect`, `Rewrite`, `Proof`), `Interpret` ->
  `Option<Entity>`, `Reify_Entity`, `Interpret_Term`, `Round_Trip`, `Is_Closed`,
  `Algebra { Name, Sort: SortKind::Enum, Operations }`, `Morphism`,
  `IdentityMorphism`, `TermEffect`/`TermRewrite`/`TermProof`.
- `ConnectorModel.rs`:
  `Connector = Container<ConnectorSubject> { Kind, From, To, Protocol, Boundary }`
  with closed `ConnectorKind`;
  `Projection = Container<ProjectionSubject> { Kind, Source, Target, Generator, Digest }`
  with closed `ProjectionKind`; the opt-in crossing descriptor stays
  `Hosted::Boundary::Descriptor::BoundaryDescriptor = Container<BoundaryKind>`
  (no parallel Boundary type).
- `Ontology/**`: TypeDescriptor/TypeRegistry/TypeGraph/TypeRelation/TypeFamily/
  TypeCategory/MetaType/TypeRole/Capability/UniversalType and the typed
  migration manifest.
- `FrameworkDescriptor` (procedural register): typed
  `Container<FrameworkDescriptorKind>` rows with closed `FrameworkStatus`,
  supersedes/consumers/owner links via `Link<R>`, generated docs register and
  gates (no hand-maintained table).
- `FunctionalityModel.rs` + `ClosedFamilyModel.rs`:
  `Functionality = Container<FunctionalityKind>` with closed
  `FunctionalityFamily` (28 families), `FunctionalityPlane`
  (Build/Product/Crate/Element/Substrate), `FunctionalityPrimitive` (20
  primitives), `FunctionalityGeneration`, `FunctionalityFields`,
  `FunctionalityRegistry`, `FunctionalitySeed`,
  `To_TypeDescriptor`/`To_TypeRegistry`/`Measure`; `Define_Closed_Module!` and
  `Define_Closed_Enum!` generate closed families from one declaration, including
  a `Labels = [...]` arm; all Carrier closed families are migrated to
  `Define_Closed_Module!` (e.g. `LawKind` labels `C1`..`N8`).
  `Maintain::Functionality` projection functions: `Project_Features`,
  `Project_Feature_Matrix`, `Project_Services`, `Project_Service_Graph`,
  `Project_Surface_Inventory`, `Project_Surface_Facts`,
  `Project_Codegen_Services`, `Project_Packages`, `Project_Crates`,
  `Catalog_From_Root`; `Surface::Functionality` adds `Family_Of_Kind`.
  `Derivation::Functionality` publishes the FunctionalityRegistry rows as the
  canonical `Store::Derived::Kind::FunctionalityRegistry` Derived kind
  (`DerivedFunctionalityRegistry`, schema
  `Land.Derived.FunctionalityRegistry/2`) and emits the typed Rust/TypeScript
  projections
  (`Element/Maintain/Configuration/Generated/FunctionalityRegistry.rs` / `.ts`)
  from the same rows; `functionality-registry` / `FunctionalityRegistryCheck`
  validate the derived rows and the persisted rows against the catalog.
- Element domain rows: Air `ApplicationState::RequestStatus` is
  `RequestStatusRow` (Kind `AirRequestStatus`, `NoticeID = RequestID`, columns
  `RequestID`/`Service`/`StartedAt`/`Status`/`Progress`), and the
  `ActiveRequest` map holds Container rows; Air
  `ApplicationState::ApplicationStateApplicationState` stays the operational
  state owner and its `ResourceUsage`/`PerformanceMetrics`/`ConnectionInfo`/
  `ConnectionHealthReport` snapshot payloads are classified boundary payloads.
  Grove `Binary::Main::Entry` rows are `BuildResultRow` (Kind
  `GroveBuildResult`, `NoticeID` = output path), `BinaryExtensionInfoRow` (Kind
  `GroveBinaryExtensionInfo`, `NoticeID` = name) and `ValidationResultRow` (Kind
  `GroveValidationResult`, `NoticeID` = valid/invalid); `RuntimeBuild` and
  `HeartbeatHandle` are classified mechanisms, while `ServiceRegistration` and
  `ServiceRegistrationResult` are external serde wire DTOs preserved verbatim.
- `Ontology::KindSeed`: `Substrate/Carrier/Source/Ontology/KindSeed.rs`
  registers the Substrate Kind markers as classified `TypeDescriptor` rows
  (`Kind_Markers`, `Kind_Descriptors`, `Validate_Kind_Completeness`) and appends
  them to `Builtin_Descriptors`, `Builtin_Registry` and `Builtin_Graph`.
- Substrate record fold: `Pulse::Record::Entry::Struct` and
  `Factory::Report::Record::Struct` are aliases of
  `Evidential::Record::Row::Row` (`EntryKind`/`EntryRow` alias
  `Evidential::Record::Row::RecordKind`/`Row`); the deleted
  `Pulse::Record::Entry` child modules and `Factory` Record inherent methods
  (`Body`/`Check`/`New`/`Parse`/`Text`) leave one row shape.
  `TestSupport::Stage::Capture::Rows` projects captured stage records into
  `Carrier::Container<Hosted::Stage::StageRecordKind>` behind the Hosted
  feature. `Rail::Descriptor` models `when`/`unless` as `Guard` over `Ability`
  descriptors and no longer recognizes the retired `Connective` attribute alias.
  `Connective` is a documented empty retired facade whose `Test/` targets are
  integration tests for `Compositional`/`Operational`; `Ownership/SizeBaseline`
  and `Common::Boundary::Rule::FacadeRoots` keep it as a retained facade root.
  Each converted Substrate crate has a `Test/Carrier.rs` behavior target
  (`Operational`, `Constructive`, `Projective`, `Pulse`, `Reactive`, `Spatial`,
  `Composite`, `Eliminate`, `Factory`, `Console`, `Lexical`). The canonical
  Container row modules are `Source/Carrier.rs` in `Composite`, `Compositional`,
  `Console`, `Constructive`, `Eliminate`, `Factory`, `Operational`,
  `Projective`, `Pulse`, `Reactive` and `Spatial`; each aliases the owning
  module's canonical row or declares its `Container` Kind.
  `Syntactic/Source/Carrier.rs` was removed; its Kind markers moved to
  `Summary::Type`/`Summary::Item`/`TypeScript::Model`. Pulse and Operational
  Kind markers moved to canonical modules: `Pulse::SpanKind` ->
  `Pulse::Span::SpanKind` (`Substrate/Pulse/Source/Span.rs`), `Pulse::WatchKind`
  -> `Pulse::Record::Watch::WatchKind`
  (`Substrate/Pulse/Source/Record/Watch.rs`), `Pulse::CaptureRingKind` ->
  `Pulse::Capture::Ring::CaptureRingKind`
  (`Substrate/Pulse/Source/Capture/Ring.rs`), `Operational::ContextKind` ->
  `Operational::Context::Type::ContextKind`
  (`Substrate/Operational/Source/Context/Type.rs`); the `Struct` aliases of
  those modules are Container row aliases, and the free operations
  `Validate_Span`/`Validate_Watch`/`Validate_Capture_Ring`/`Validate_Context`,
  `New`/constructors live beside them. The deleted
  `Pulse::Carrier::{SpanBody, WatchBody, CaptureRingBody, Validate_Span, Validate_Watch, Validate_Capture_Ring, Span_From, Watch_From, Ring_From}`
  and `Operational::Carrier::{ContextBody, Validate_Context, Context_From}`
  bodies are superseded by these canonical rows. Constructive
  `Requirement::Declaration::Spec::RequirementKind` (with the
  `RequirementKind::Body` const pattern; deleted `Carrier`
  `RequirementBody`/`Validate_Requirement`/`RequirementKind`), Factory
  `Declaration::{DeclarationKind, Struct, New}` (deleted `DeclarationBody`/
  `Validate_Declaration`/`DeclarationKind`/`DeclarationRow`/`Declaration_From`;
  Kind lives at `Declaration.rs`), and Projective
  `ProjectionPlanKind`/`ProjectionColumnKind`/`RenderCellKind` in
  `Render/{Plan,Column,Cell}.rs` (deleted `ProjectionPlanBody`/
  `ProjectionColumnBody`/`RenderCellBody`/`Validate_*`/`Plan_From`/`Column_From`/
  `RenderCell_From`; `ProjectionKind`/`ProjectionBody`/`Projection_From` remain
  in `Carrier.rs`; the Store `Projection!` macro now uses `Plan::New`), and
  Eliminate `OptionsKind` at `Eliminate/Source/Contract/Options.rs` (deleted
  `Eliminate::Carrier::{OptionsBody, Validate_Options, OptionsRow, Options_From}`;
  `Options::ContractOptionsRow` is a Container row alias; the
  `Contract::Options`/`New` Default inherent method is replaced by free
  `Fn`/`Of`/`With_Inline_Comments`, with `Body.MaxSize`/`Body.InlineComments`
  migrations) are canonical; `KindSeed` TypeIDs are module-qualified.
- `Ontology::Seed` + `Ontology::Framework`:
  `Seed { Builtin_Descriptors, Builtin_Registry, Builtin_Graph, Profile_Of, Aliases_Of }`
  and
  `Framework { FrameworkDescriptor, FrameworkStatus, Seed_Descriptors, Validate_Register }`
  seed the ontology and framework register from canonical descriptors; the
  framework register is generated/validated (task-165).
- Mountain IPC commands: `Mountain::IPC::CommandDescriptor`
  (`Element/Mountain/Configuration/Source/IPC/CommandDescriptor.rs` +
  `CommandDescriptor/{CommandDescriptor,Context,Row,FileRows,DomainRows,Expand, All,Find}.rs`)
  is the single runtime command descriptor owner. `FileRows` holds 12 `file:*`
  rows, `DomainRows` holds 158 non-file rows; `All::File::Fn` and
  `All::Domain::Fn` expose feature-gated slices (`ReactorCommands`,
  `ReactorDomainCommands`), `Find::Fn` binary-searches them, `Expand::Valid`
  const-evaluates order/metadata/argument/capability policy, and
  `Capability_Valid_File`/`Capability_Valid_Domain`/`FILE_ROW_COUNT`/
  `DOMAIN_ROW_COUNT`/`File_All`/`Domain_All` complete the contract. Provenance
  source labels are `CommandDescriptor::File` / `CommandDescriptor::Domain`;
  `ReactorParity = [ReactorSchema]` (Legacy fallback removed).
  `IPC::CommandRuntime`
  (`Element/Mountain/Configuration/Source/IPC/CommandRuntime.rs` +
  `CommandRuntime/**`: `Slice.rs`, `Command/{File,Domain}.rs`,
  `Decode/{Argument,DecodeArg,DecodedValue,Fn,Remaining,Validate}.rs`,
  `ExecutionContext.rs`, `Proactor/{Completion,Event,ImplProactor}.rs`,
  `Plan/{Available,Current,Requirements}.rs`,
  `Runtime/{Capacity,Detached,Dispatch,Execute,Handle}.rs`) is the single
  unified runtime owner: `Slice::Trait` parameterises File/Domain,
  `Command::File` and `Command::Domain` are the command enums, and
  Decode/Dispatch/Plan/ ExecutionContext/Proactor/Runtime are unified with
  private slice execute functions. The deleted `IPC/ReactorCommands/**` (58
  files), `IPC/ReactorDomainCommands/**` (50 files) and
  `IPC/ReactorDomainCommands.rs` are superseded; the Cargo feature names
  `ReactorCommands` and `ReactorDomainCommands` are preserved.
- Route ownership:
  `Common::Domain::Route::{Routes, Presets, Profiles, Overlays}` and
  `Common::Domain::RouteShell::{Table, Row, Project}` are the canonical route
  owners. `Maintain Build/Resolution/Route/Parse::Tables::Fn` is a direct
  projection of them (no runtime source parsing; the deleted
  `Parse/{Block,Strip_Comments,Entries,Strings,EXTRA_PROFILES}` and
  `Shell/{AUTHORED_ROUTES,AUTHORED_SHELLS,SHELLS,SHELL_ROUTES, ROUTE_SHELL_FACT_PATHS,Route_Shell_Fact_Cache}`
  modules are superseded), and `Preset::Presets::List` derives from
  `Routes::All_Presets`, `Preset::Preset_Wind_Route` from
  `Routes::Representative_Of`, and `Shells`/`Route_Of` from `RouteShell::Table`
  plus the reflected fact.
- Route generation: `Maintain.Codegen.Route`
  (`Element/Maintain/CodegenRoute/Source/Route.rs`; `Verb::Enum::Route`,
  `Operations::Const` row `Route`, `Registry::Codegen_Verbs` operation order 25
  / enum order 27, `GeneratorRegistry::Generators` row `Maintain.Codegen.Route`,
  `CodegenCheck` gate) consumes `Common::Configuration/Source/Domain/Route` and
  `Domain/RouteShell` and emits
  `Wind Route/Value/{Profiles,ProfileRoutes, Overlays,ShellVariants,RoutePresets}.ts` +
  `Dimension/*`, `Cocoon RoutePolicies.ts`, `Sky ShellTable.ts` and
  `Wind RouteCatalog.ts` through the Common renderers
  `Common::Domain::Route::Project::{RoutePolicies, RouteCatalog, RoutePresets}`
  and `Common::Domain::RouteShell::{Table, Project}`. The generated counts are
  48 profiles, 48 profile routes, 17 overlays and 10 shell variants from
  `Common::Domain::Route::{Profiles,Overlays,Routes}` + `RouteShell::Table` (no
  legacy hand mirrors). `Maintain.Codegen.Framework`
  (`Element/Maintain/CodegenFramework/Source/Framework.rs`,
  `GeneratorRegistry::Generators` row `Maintain.Codegen.Framework`) renders
  `Documentation/GitHub/FrameworkRegister.md` from
  `Carrier::Ontology::Framework::Seed_Descriptors` (validated by
  `Validate_Register`, rendered through `CodegenFramework::Framework::Render`);
  the rendered doc is generated and must equal that renderer, and Maintain
  Validate validator `framework-register` enforces the framework-register laws;
  the VerificationMatrix row is `contract.framework-register`;
  `RouteShell::Fallback`/`Fallback_Shells`/`Fallback_Route` are functions
  projecting `Table`. Domain projections:
  `Element/Common/Configuration/Source/Surface/Functionality.rs`
  (`Surface::Functionality::{Family_Of, Plane_Of, State_Of, Owner_Of, From_Descriptor, From_Rows, Registry, Validate}`)
  and `Element/Maintain/Configuration/Source/Functionality.rs`
  (`Maintain::Functionality::{Catalog, Validate, Measure, Summary, Project_TypeRegistry}`).

Collision renames: the Maintain telemetry crate and CLI verb are
`TelemetryStack` (`Element/Maintain/TelemetryStack`, CLI `TelemetryStack`); the
root compose directory is `TelemetryStack/`; the Option-like kernel row is
`Kernel::Optional`; the Common transport policy enum is `TransportCarrier`; and
`Hosted::Template::Substitute` uses canonical `Placeholder` holes.

## Self-solution fixed point

Land is an exact solution of itself: `S ≅ Realize(SystemDescriptor(S))`. The
canonical owner is `Carrier::Ontology::SelfSolution` at
`Substrate/Carrier/Source/Ontology/SelfSolution.rs` + `SelfSolution/**` (19
files), re-exported by `Carrier::*`, `Common::Notice::*` and
`Common::Ontology::*`. Its Container rows and Kinds are `System`/`SystemKind`/
`SystemRow`, `SystemDescriptor`/`SystemDescriptorKind`/`SystemDescriptorRow`,
`Realization`/`RealizationKind`/`RealizationRow` (closed `RealizationPlane`:
LandRust, LandTypeScript, VSCodeRust, VSCodeNode, BuildSystem, ProductPlane;
`RealizationLanguage`: Rust, TypeScript, Node, Mixed), `Solve`, `Realize`,
`VerifyFixedPoint`, `FixedPoint`, `Equivalence`, `Parity` + `ParityObligation`,
`Conformance` + `ConformanceCheck` + closed `ConformanceCheckKind`
(DescriptorPresent, RealizationPresent, StatusResolved, ProjectionResolved,
ProjectionDigest, CanonicalPresent, ScopeStratified), `Certificate` + closed
`CertificateFamily` (FixedPoint, Equivalence, Parity, Conformance, Coverage,
Fulfillment, Exactness), `Evidence` + closed `EvidenceFamily` (Source,
Descriptor, Realization, Projection, Digest, Gate, Validator, Test, Relation,
Coverage, Fulfillment, Placeholder), `SolutionScope` (canonical `Scope` row with
`ScopeKind`/`ScopeRow`/`RequiredContainer`; aliased `SolutionScope` to avoid the
channel `Scope = String` alias), `SelfSolutionRegister` and `ExactnessReport`.
It reuses `ConnectorModel::Projection` (extended `ProjectionKind`: Node,
BuildArtifact, VM, Test, Configuration; `ProjectionFields`: Realization,
Idempotent), `ContainerCoverage`/ `ContainerFulfillment` measurement rows, and
`Carrier::Define_Closed_Module!` families; digests are pure Carrier semantic
identity (FNV-1a 64-bit hex) agreeing with `Hosted::Digest`. Type relations use
Contains, Generates, Projects, Resolves, Implements, MapsTo, EquivalentTo,
Verifies, References, Checks and Measures; equivalence rows accept only
EquivalentTo/MapsTo.

Five layers: self-description, self-generation, self-validation, self-hosting
and self-solution. `Canonical_Type_Descriptors`,
`Canonical_Descriptor_Relations`, `Canonical_Type_IDs`, `Canonical_Scope`,
`Canonical_Realizations`, `Canonical_Projections`, `Canonical_Equivalences` and
`Canonical_Register` feed one stratified descriptor-complete
verification-pending register (`Solve::New`, `Realize::From_Projection`,
`Realize_Descriptor`, `Verify_Fixed_Point`, `Derive_Obligations`,
`Build_Conformance`, `Check_Exactness`, `Certificate_Claims_Hold`, digest and ID
functions, `New_Projection`, `Digest_Of_Projection`, `Is_Projection_Stable`,
`Validate_*_Body` laws). `Verify_Fixed_Point` checks the digest-keyed
`S = Realize(SystemDescriptor(S))`; `Derive_Obligations`, `Build_Conformance`
and `Check_Exactness` measure parity, conformance, coverage and fulfillment. The
canonical verification-pending state is 17 described types, `Scope:Land`
coverage 17/17, fulfillment 0/17, fixed point Equivalent=true / Stable=false,
one explicit Deferred residual gap `Placeholder:Scope:Land:Verification`, VS
Code Rust/Node parity 10/10, six conformance rows hold, and Exact=false until
task-190. `Maintain Validate` validator `self-solution`
(`Element/Maintain/Configuration/Source/Validate/Check/Self_Solution.rs`) and
Gate `SelfSolutionCheck`
(`Element/Maintain/Configuration/Source/Gate/Check/Surface/Self_Solution_Check.rs`)
enforce the laws; the VerificationMatrix row is `contract.self-solution`.
Follow-ups: task-187 (TS projection), task-188 (Store::Derived/Derivation
catalog), task-189/190, task-113. Fixed-point runtime verification is deferred
with the rest of the verification phase
(`cargo check -p Carrier --offline -j 2`,
`cargo test -p Carrier --offline -j 2`,
`Maintain Validate --Only self-solution`,
`Maintain Gate --Only SelfSolutionCheck`).

## Conversion and naming policy

- Convert every first-party owner, consumer, generated projection, test,
  fixture, document, key and gate to this one schema: Container/Notice rows,
  `Link<R>`/`Edge<R>`, `Facet`/`Facets`, Channel/Route/Delivery, Placeholder,
  Carrier/Sort/Entity, measurement types, Kind subjects and aliases, and the
  Type Ontology descriptors.
- Names use full words, singular forms, present-tense action verbs and canonical
  acronym casing (`TypeID`, not `TypeId`); external and upstream names stay
  verbatim. Semantic classification precedes renaming.
- Tests express type-system behavior (Container/Carrier contracts, laws,
  invariants, edge/error/fallback/ownership/coverage behavior); literal,
  snapshot and count tests that restate generated owners are pruned, while
  behavioral coverage and negative controls stay. The Common type-system
  behavior target is `Element/Common/Test/TypeSystem.rs` with
  `Test/TypeSystem/**` modules; Surface behavior tests live in
  `Element/Common/Configuration/Source/Surface/Test.rs`; `Maintain Validate`
  Container/Carrier and Ontology validators (`container-measurement`,
  `container-placeholder`, `container-ownership`, `container-catalog`,
  `ontology-classification`) are anchored in the VerificationMatrix rows.
- Implementation is static-only until verification is explicitly authorized.
  Deferred verification commands: `carnage check -w .`,
  `cargo check -p <crate> --offline -j 2`, `Maintain Validate`, `Maintain Gate`,
  `Maintain Test --Check`, and the owning crate test targets.

---

**Project Maintainers:** Source Open
([Source/Open@Editor.Land](mailto:Source/Open@Editor.Land)) |
[GitHub Repository](https://github.com/CodeEditorLand/Land) |
[Report an Issue](https://github.com/CodeEditorLand/Land/issues)

---

## Reference Links

[Air]:
	https://github.com/CodeEditorLand/Air/blob/Current/Documentation/GitHub/README.md
[Cache]:
	https://github.com/CodeEditorLand/Cache/blob/Current/Documentation/GitHub/README.md
[Cocoon]:
	https://github.com/CodeEditorLand/Cocoon/blob/Current/Documentation/GitHub/README.md
[Common]:
	https://github.com/CodeEditorLand/Common/blob/Current/Documentation/GitHub/README.md
[Echo]:
	https://github.com/CodeEditorLand/Echo/blob/Current/Documentation/GitHub/README.md
[Editor]: https://github.com/DependencyCodeEditorLand/Editor
[Exchange]:
	https://github.com/CodeEditorLand/Exchange/blob/Current/Documentation/GitHub/README.md
[Grove]:
	https://github.com/CodeEditorLand/Grove/blob/Current/Documentation/GitHub/README.md
[Land]: https://github.com/CodeEditorLand/Land
[Maintain]:
	https://github.com/CodeEditorLand/Maintain/blob/Current/Documentation/GitHub/README.md
[Mist]:
	https://github.com/CodeEditorLand/Mist/blob/Current/Documentation/GitHub/README.md
[Mountain]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Documentation/GitHub/README.md
[Rest]:
	https://github.com/CodeEditorLand/Rest/blob/Current/Documentation/GitHub/README.md
[SideCar]:
	https://github.com/CodeEditorLand/SideCar/blob/Current/Documentation/GitHub/README.md
[Sky]:
	https://github.com/CodeEditorLand/Sky/blob/Current/Documentation/GitHub/README.md
[Vine]:
	https://github.com/CodeEditorLand/Vine/blob/Current/Documentation/GitHub/README.md
[Water]: https://github.com/CodeEditorLand/Water
[Wind]:
	https://github.com/CodeEditorLand/Wind/blob/Current/Documentation/GitHub/README.md
[Worker]:
	https://github.com/CodeEditorLand/Worker/blob/Current/Documentation/GitHub/README.md
[ArchitectureDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Architecture.md
[RustInfrastructureDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/RustInfrastructure.md
[SharedPrimitivesDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Ownership/SharedPrimitives.md
