//! # Carrier::Ontology::Migration::Classification: typed migration classification groups
//!
//! ## Contract
//!
//! - `MigrationClassification::Struct` is the typed classification group shared
//!   by manifest rows: closed family/category/meta-type, typed roles and
//!   capabilities, compatibility requirement, migration status and rationale
//!   (no stringly bag, no inheritance tree).
//! - `GROUPS` is the one static table of classification groups; `Get` resolves
//!   a group id.
//!
//! ## Limits
//!
//! - Classification metadata only; manifest rows live in `Manifest`, validation
//!   in `Validation`.

/// Stable classification group identity.
pub type ClassificationID = &'static str;

/// One typed migration classification group shared by manifest rows.
pub mod MigrationClassification {
	/// One migration classification group row.
	#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize)]
	pub struct Struct {
		/// Stable classification group identity.
		pub ID: super::ClassificationID,

		/// Closed type family.
		pub Family: crate::Ontology::Classification::TypeFamily::Enum,

		/// Closed type category.
		pub Category: crate::Ontology::Classification::TypeCategory::Enum,

		/// Closed meta-type domain.
		pub MetaType: crate::Ontology::Classification::MetaType::Enum,

		/// Roles the classified types play.
		pub Roles: &'static [crate::Ontology::Classification::TypeRole::Enum],

		/// Capabilities the classified types carry.
		pub Capabilities: &'static [crate::Ontology::Capabilities::Capability::Enum],

		/// Compatibility requirement.
		pub Compatibility: crate::Ontology::Migration::Compatibility::CompatibilityRequirement::Enum,

		/// Migration lifecycle status.
		pub Status: crate::Ontology::Migration::Status::MigrationStatus::Enum,

		/// Portable classification rationale.
		pub Rationale: &'static str,
	}

	impl Struct {
		/// Validates this classification group through the migration validation
		/// owner.
		pub fn Validate(&self) -> Result<(), String> {
			super::super::Validation::Validate_Classification_Group(self)
		}
	}
}

/// Roles set `Container`.
pub const Roles_Container: &[TypeRole::Enum] =
	&[TypeRole::Enum::Container, TypeRole::Enum::Contained];

/// Roles set `Notice`.
pub const Roles_Notice: &[TypeRole::Enum] = &[
	TypeRole::Enum::Subject,
	TypeRole::Enum::Communicator,
	TypeRole::Enum::Contained,
];

/// Roles set `Structure`.
pub const Roles_Structure: &[TypeRole::Enum] = &[
	TypeRole::Enum::Container,
	TypeRole::Enum::Contained,
	TypeRole::Enum::Subject,
];

/// Roles set `Entity`.
pub const Roles_Entity: &[TypeRole::Enum] =
	&[TypeRole::Enum::Subject, TypeRole::Enum::Contained];

/// Roles set `Function`.
pub const Roles_Function: &[TypeRole::Enum] =
	&[TypeRole::Enum::Actor, TypeRole::Enum::Origin];

/// Roles set `Process`.
pub const Roles_Process: &[TypeRole::Enum] =
	&[TypeRole::Enum::Actor, TypeRole::Enum::Origin];

/// Roles set `State`.
pub const Roles_State: &[TypeRole::Enum] =
	&[TypeRole::Enum::Subject, TypeRole::Enum::Contained];

/// Roles set `Event`.
pub const Roles_Event: &[TypeRole::Enum] =
	&[TypeRole::Enum::Communicator, TypeRole::Enum::Contained];

/// Roles set `Relation`.
pub const Roles_Relation: &[TypeRole::Enum] =
	&[TypeRole::Enum::Subject, TypeRole::Enum::Contained];

/// Roles set `Property`.
pub const Roles_Property: &[TypeRole::Enum] =
	&[TypeRole::Enum::Subject, TypeRole::Enum::Contained];

/// Roles set `Constraint`.
pub const Roles_Constraint: &[TypeRole::Enum] = &[
	TypeRole::Enum::Observer,
	TypeRole::Enum::Origin,
	TypeRole::Enum::Subject,
];

/// Roles set `Modality`.
pub const Roles_Modality: &[TypeRole::Enum] =
	&[TypeRole::Enum::Subject, TypeRole::Enum::Observer];

/// Roles set `Information`.
pub const Roles_Information: &[TypeRole::Enum] = &[
	TypeRole::Enum::Subject,
	TypeRole::Enum::Communicator,
	TypeRole::Enum::Contained,
];

/// Roles set `Semantic`.
pub const Roles_Semantic: &[TypeRole::Enum] =
	&[TypeRole::Enum::Subject, TypeRole::Enum::Contained];

/// Roles set `Cognitive`.
pub const Roles_Cognitive: &[TypeRole::Enum] =
	&[TypeRole::Enum::Observer, TypeRole::Enum::Subject];

/// Roles set `Transformation`.
pub const Roles_Transformation: &[TypeRole::Enum] =
	&[TypeRole::Enum::Origin, TypeRole::Enum::Actor];

/// Roles set `Emanation`.
pub const Roles_Emanation: &[TypeRole::Enum] =
	&[TypeRole::Enum::Origin, TypeRole::Enum::Communicator];

/// Roles set `Severance`.
pub const Roles_Severance: &[TypeRole::Enum] =
	&[TypeRole::Enum::Origin, TypeRole::Enum::Observer];

/// Roles set `Channel`.
pub const Roles_Channel: &[TypeRole::Enum] =
	&[TypeRole::Enum::Communicator, TypeRole::Enum::Contained];

/// Capabilities set `Container`.
pub const Capabilities_Container: &[Capability::Enum] = &[
	Capability::Enum::Contain,
	Capability::Enum::Store,
	Capability::Enum::Organize,
	Capability::Enum::Separate,
];

/// Capabilities set `Notice`.
pub const Capabilities_Notice: &[Capability::Enum] = &[
	Capability::Enum::Notify,
	Capability::Enum::Announce,
	Capability::Enum::Reference,
	Capability::Enum::Observe,
];

/// Capabilities set `Structure`.
pub const Capabilities_Structure: &[Capability::Enum] = &[
	Capability::Enum::Contain,
	Capability::Enum::Store,
	Capability::Enum::Organize,
	Capability::Enum::Reference,
	Capability::Enum::Observe,
];

/// Capabilities set `Entity`.
pub const Capabilities_Entity: &[Capability::Enum] = &[
	Capability::Enum::Reference,
	Capability::Enum::Store,
	Capability::Enum::Observe,
];

/// Capabilities set `Function`.
pub const Capabilities_Function: &[Capability::Enum] = &[
	Capability::Enum::Transform,
	Capability::Enum::Generate,
	Capability::Enum::Observe,
];

/// Capabilities set `Process`.
pub const Capabilities_Process: &[Capability::Enum] = &[
	Capability::Enum::Transform,
	Capability::Enum::Separate,
	Capability::Enum::Generate,
];

/// Capabilities set `State`.
pub const Capabilities_State: &[Capability::Enum] = &[
	Capability::Enum::Store,
	Capability::Enum::Reference,
	Capability::Enum::Observe,
];

/// Capabilities set `Event`.
pub const Capabilities_Event: &[Capability::Enum] =
	&[Capability::Enum::Notify, Capability::Enum::Announce];

/// Capabilities set `Relation`.
pub const Capabilities_Relation: &[Capability::Enum] =
	&[Capability::Enum::Reference, Capability::Enum::Contain];

/// Capabilities set `Property`.
pub const Capabilities_Property: &[Capability::Enum] =
	&[Capability::Enum::Store, Capability::Enum::Reference];

/// Capabilities set `Constraint`.
pub const Capabilities_Constraint: &[Capability::Enum] = &[
	Capability::Enum::Observe,
	Capability::Enum::Separate,
	Capability::Enum::Reference,
];

/// Capabilities set `Modality`.
pub const Capabilities_Modality: &[Capability::Enum] =
	&[Capability::Enum::Reference, Capability::Enum::Observe];

/// Capabilities set `Information`.
pub const Capabilities_Information: &[Capability::Enum] = &[
	Capability::Enum::Notify,
	Capability::Enum::Announce,
	Capability::Enum::Reference,
	Capability::Enum::Observe,
];

/// Capabilities set `Semantic`.
pub const Capabilities_Semantic: &[Capability::Enum] =
	&[Capability::Enum::Reference, Capability::Enum::Store];

/// Capabilities set `Cognitive`.
pub const Capabilities_Cognitive: &[Capability::Enum] =
	&[Capability::Enum::Observe, Capability::Enum::Reference];

/// Capabilities set `Transformation`.
pub const Capabilities_Transformation: &[Capability::Enum] =
	&[Capability::Enum::Transform, Capability::Enum::Generate];

/// Capabilities set `Emanation`.
pub const Capabilities_Emanation: &[Capability::Enum] =
	&[Capability::Enum::Generate, Capability::Enum::Notify];

/// Capabilities set `Severance`.
pub const Capabilities_Severance: &[Capability::Enum] =
	&[Capability::Enum::Separate, Capability::Enum::Observe];

/// Capabilities set `Channel`.
pub const Capabilities_Channel: &[Capability::Enum] = &[
	Capability::Enum::Notify,
	Capability::Enum::Announce,
	Capability::Enum::Reference,
];

/// Every migration classification group in authored order.
pub static GROUPS: &[MigrationClassification::Struct] = &[
	MigrationClassification::Struct {
		ID: "CoreContainer",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Container,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Container,

		Capabilities: Capabilities_Container,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Universal Container<Subject: Kind> row/container constructor; Notice/Row/Item are canonical aliases; Kind schema binds typed slots; Container is the Structure-family role.",
	},
	MigrationClassification::Struct {
		ID: "CoreContainerAlias",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Container,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Container,

		Capabilities: Capabilities_Container,

		Compatibility: CompatibilityRequirement::Enum::CanonicalAlias,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Canonical alias of Container (Notice/Row/Item/Nest): same value with Item/communication role; no parallel root.",
	},
	MigrationClassification::Struct {
		ID: "CoreNoticeAlias",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Container,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Container,

		Capabilities: Capabilities_Container,

		Compatibility: CompatibilityRequirement::Enum::CanonicalAlias,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Notice<Subject: Kind> = Container<Subject: Kind>: canonical Item/communication alias of the universal Container row; roles compose Structure Container and Information Notice capabilities; relations via Link<R>; no inheritance tree.",
	},
	MigrationClassification::Struct {
		ID: "CoreLink",

		Family: TypeFamily::Enum::Relation,

		Category: TypeCategory::Enum::Link,

		MetaType: MetaType::Enum::Relation,

		Roles: Roles_Relation,

		Capabilities: Capabilities_Relation,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Link<R> = Container<RelationSubject<R>>; Edge<R> alias; realized links resolve Source/Target EntityIDs (L7 no null target).",
	},
	MigrationClassification::Struct {
		ID: "CoreLinkAlias",

		Family: TypeFamily::Enum::Relation,

		Category: TypeCategory::Enum::Link,

		MetaType: MetaType::Enum::Relation,

		Roles: Roles_Relation,

		Capabilities: Capabilities_Relation,

		Compatibility: CompatibilityRequirement::Enum::CanonicalAlias,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Canonical alias of Link (Edge, TypeLink, ContainsLink, PartOfLink).",
	},
	MigrationClassification::Struct {
		ID: "CoreRelationAlias",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Container,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Container,

		Capabilities: Capabilities_Container,

		Compatibility: CompatibilityRequirement::Enum::CanonicalAlias,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Canonical alias of RelationRow (LinkRow, TypeLinkRow).",
	},
	MigrationClassification::Struct {
		ID: "CoreRelationSubject",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Schema,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "RelationSubject<R> is the generic Kind marker for Link<R> (renamed from RelationKind<R> to avoid closed-enum namespace collision).",
	},
	MigrationClassification::Struct {
		ID: "CoreKind",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Schema,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Kind is the schema trait of Container: binds typed slots Body/Status/Authority/Rule/Origin/Measure/Context/Channel/Link/Ability/View/Store/Layout/Wire/Shape/Facets and Name/Columns/Validate.",
	},
	MigrationClassification::Struct {
		ID: "CoreFacet",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Facet,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::CanonicalAlias,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Facet = Container<FacetKind>; canonical FacetRow::Struct carries the closed NoticeFacet family; facets link by Contains/PartOf.",
	},
	MigrationClassification::Struct {
		ID: "CoreFacetAlias",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Facet,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::CanonicalAlias,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Canonical alias of Facet; facet family aliases are the same canonical Facet row (no parallel facet row); FacetDescriptor removed.",
	},
	MigrationClassification::Struct {
		ID: "CoreFacets",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Collection,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Facets is the typed collection BBTreeMap<NoticeFacet::Enum, Facet>; no parallel facet collection.",
	},
	MigrationClassification::Struct {
		ID: "CoreFacetsAlias",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Collection,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::CanonicalAlias,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Canonical alias of Facets (FacetCollection, NoticeFacets, FacetsCollection); propagate rename.",
	},
	MigrationClassification::Struct {
		ID: "CoreChannel",

		Family: TypeFamily::Enum::Process,

		Category: TypeCategory::Enum::Channel,

		MetaType: MetaType::Enum::Process,

		Roles: Roles_Channel,

		Capabilities: Capabilities_Channel,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Channel is the core transport model (Channel/NoticeChannelRoute/NoticeChannelDelivery/ChannelKind); SurfaceTaxonomy::Channel only re-exports core types.",
	},
	MigrationClassification::Struct {
		ID: "CoreChannelAlias",

		Family: TypeFamily::Enum::Process,

		Category: TypeCategory::Enum::Channel,

		MetaType: MetaType::Enum::Process,

		Roles: Roles_Channel,

		Capabilities: Capabilities_Channel,

		Compatibility: CompatibilityRequirement::Enum::CanonicalAlias,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Canonical alias of Channel (NoticeChannel).",
	},
	MigrationClassification::Struct {
		ID: "CoreClosedAlias",

		Family: TypeFamily::Enum::Modality,

		Category: TypeCategory::Enum::Modality,

		MetaType: MetaType::Enum::Modality,

		Roles: Roles_Modality,

		Capabilities: Capabilities_Modality,

		Compatibility: CompatibilityRequirement::Enum::CanonicalAlias,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Canonical alias of a closed taxonomy enum (ChannelKindValue/ChannelKindType = ChannelKind).",
	},
	MigrationClassification::Struct {
		ID: "CoreSlotAlias",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Container,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Container,

		Capabilities: Capabilities_Container,

		Compatibility: CompatibilityRequirement::Enum::CanonicalAlias,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Kind slot row alias (Rule/Origin/Measure/Context/Ability/View/Store/Layout/Shape/Wire and Notice* aliases = typed *Fields rows); canonical alias only.",
	},
	MigrationClassification::Struct {
		ID: "CoreClosedModality",

		Family: TypeFamily::Enum::Modality,

		Category: TypeCategory::Enum::Modality,

		MetaType: MetaType::Enum::Modality,

		Roles: Roles_Modality,

		Capabilities: Capabilities_Modality,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Closed taxonomy enum of the canonical Container/Carrier/Ontology layer (ALL/As_Str/From_Str).",
	},
	MigrationClassification::Struct {
		ID: "CoreCarrierRow",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Container,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Container,

		Capabilities: Capabilities_Container,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Typed row body of the canonical Container/Carrier/Ontology layer (Struct inside a domain row module).",
	},
	MigrationClassification::Struct {
		ID: "CoreSort",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Schema,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Sort<S> trait and SortKind taxonomy index the Carrier family; one sort per semantic carrier set.",
	},
	MigrationClassification::Struct {
		ID: "CoreAtom",

		Family: TypeFamily::Enum::Entity,

		Category: TypeCategory::Enum::Atom,

		MetaType: MetaType::Enum::Entity,

		Roles: Roles_Entity,

		Capabilities: Capabilities_Entity,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Atom is a minimal Entity/Container with no required child Containers; primitive value atoms are slot payload types.",
	},
	MigrationClassification::Struct {
		ID: "CoreEntity",

		Family: TypeFamily::Enum::Entity,

		Category: TypeCategory::Enum::Entity,

		MetaType: MetaType::Enum::Entity,

		Roles: Roles_Entity,

		Capabilities: Capabilities_Entity,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Entity = Carrier<EntitySort> = Container/Notice | Link | Facet | Channel | Placeholder | Atom.",
	},
	MigrationClassification::Struct {
		ID: "CoreContainerRef",

		Family: TypeFamily::Enum::Relation,

		Category: TypeCategory::Enum::Relation,

		MetaType: MetaType::Enum::Relation,

		Roles: Roles_Relation,

		Capabilities: Capabilities_Relation,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "ContainerRef = Resolved(EntityId, TypeTag) | Inline(Atom) | Pending(PlaceholderId); typed reference with no null target.",
	},
	MigrationClassification::Struct {
		ID: "CoreContainerBodyAlias",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Container,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Container,

		Capabilities: Capabilities_Container,

		Compatibility: CompatibilityRequirement::Enum::CanonicalAlias,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Canonical alias of ContainerFields (ContainerBody = ContainerFields::Struct).",
	},
	MigrationClassification::Struct {
		ID: "CorePlaceholder",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Placeholder,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Placeholder<Container, Notice> = Container<PlaceholderKind>; typed hole for expected unresolved Entity; states Reserved/Planned/Missing/Stub/Unresolved/Deferred/FallbackOnly/Resolved.",
	},
	MigrationClassification::Struct {
		ID: "CoreNoticeKind",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Schema,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Domain Kind subject created by Define_Notice_Kind!; canonical Container subject schema.",
	},
	MigrationClassification::Struct {
		ID: "CoreNoticeBodyAlias",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Container,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Container,

		Capabilities: Capabilities_Container,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Descriptor-shaped Notice body/row compatibility alias; migrate consumers to Row<SurfaceKind> / SurfaceDescriptorRow; SurfaceDescriptor = Notice<SurfaceKind>.",
	},
	MigrationClassification::Struct {
		ID: "CoreSurfaceDescriptorRow",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Container,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Container,

		Capabilities: Capabilities_Container,

		Compatibility: CompatibilityRequirement::Enum::CanonicalAlias,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Descriptor body row; canonical alias SurfaceDescriptorRow = Descriptor::Struct; SurfaceDescriptor = Notice<SurfaceKind>.",
	},
	MigrationClassification::Struct {
		ID: "CoreDescriptorSeed",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Container,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Container,

		Capabilities: Capabilities_Container,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generic Seed name qualified by its owning Descriptor module; rename propagates through Surface/Descriptor.rs and consumers.",
	},
	MigrationClassification::Struct {
		ID: "CoreSurfaceKind",

		Family: TypeFamily::Enum::Modality,

		Category: TypeCategory::Enum::Modality,

		MetaType: MetaType::Enum::Modality,

		Roles: Roles_Modality,

		Capabilities: Capabilities_Modality,

		Compatibility: CompatibilityRequirement::Enum::CanonicalAlias,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Closed surface taxonomy; canonical alias SurfaceKind = Kind::Enum; Surface is the thin domain namespace over Notice<SurfaceKind>.",
	},
	MigrationClassification::Struct {
		ID: "CoreSurfacePatternKind",

		Family: TypeFamily::Enum::Modality,

		Category: TypeCategory::Enum::Modality,

		MetaType: MetaType::Enum::Modality,

		Roles: Roles_Modality,

		Capabilities: Capabilities_Modality,

		Compatibility: CompatibilityRequirement::Enum::CanonicalAlias,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Closed surface pattern taxonomy; canonical alias SurfacePatternKind = Pattern::Enum.",
	},
	MigrationClassification::Struct {
		ID: "CoreSurfacePatternMarker",

		Family: TypeFamily::Enum::Modality,

		Category: TypeCategory::Enum::Modality,

		MetaType: MetaType::Enum::Modality,

		Roles: Roles_Modality,

		Capabilities: Capabilities_Modality,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Closed pattern marker implementing SurfacePattern/CommunicationPattern over the one generic contract.",
	},
	MigrationClassification::Struct {
		ID: "CoreSurfaceTrait",

		Family: TypeFamily::Enum::Function,

		Category: TypeCategory::Enum::Function,

		MetaType: MetaType::Enum::Function,

		Roles: Roles_Function,

		Capabilities: Capabilities_Function,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Generic SurfacePattern/CommunicationPattern contract trait; one generic contract over typed pattern markers.",
	},
	MigrationClassification::Struct {
		ID: "CoreSurfaceMeasurement",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Container,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Container,

		Capabilities: Capabilities_Container,

		Compatibility: CompatibilityRequirement::Enum::CanonicalAlias,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Canonical alias SurfaceMeasurement = Measurement::Struct; counts rows by kind/pattern/family/owner/state.",
	},
	MigrationClassification::Struct {
		ID: "CoreSurfaceRow",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Container,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Container,

		Capabilities: Capabilities_Container,

		Compatibility: CompatibilityRequirement::Enum::CanonicalAlias,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Canonical row alias (GapRow/EffectRow/KnowledgeRow/ProcessRow = Row/Struct body of its Surface namespace).",
	},
	MigrationClassification::Struct {
		ID: "CoreSurfaceAlias",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Container,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Container,

		Capabilities: Capabilities_Container,

		Compatibility: CompatibilityRequirement::Enum::CanonicalAlias,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Canonical domain alias over Notice<Subject> (Gap = Notice<GapKind>); thin Surface namespace, never a parallel root.",
	},
	MigrationClassification::Struct {
		ID: "CoreTypeShapeRow",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Container,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Container,

		Capabilities: Capabilities_Container,

		Compatibility: CompatibilityRequirement::Enum::CanonicalAlias,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "TypeShape row body; canonical alias TypeShapeRow = TypeShape::Struct/Row; TypeShape = Notice<TypeShapeKind>.",
	},
	MigrationClassification::Struct {
		ID: "CoreTypeShapeAlias",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Container,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Container,

		Capabilities: Capabilities_Container,

		Compatibility: CompatibilityRequirement::Enum::CanonicalAlias,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "TypeShape = Notice<TypeShapeKind>; Surface::TypeShape stays as domain namespace over the one schema.",
	},
	MigrationClassification::Struct {
		ID: "CoreGapGraphCounts",

		Family: TypeFamily::Enum::Information,

		Category: TypeCategory::Enum::Report,

		MetaType: MetaType::Enum::Information,

		Roles: Roles_Information,

		Capabilities: Capabilities_Information,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Module-qualified graph counts row name (GapGraphCounts); propagate rename through Surface/Gap/Graph.rs and consumers.",
	},
	MigrationClassification::Struct {
		ID: "NamespaceModule",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Namespace,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "Module namespace declaration; classified as Structure/Namespace; file/module path unchanged unless the owning conversion renames it.",
	},
	MigrationClassification::Struct {
		ID: "Mapped_RenamePropagate_Container_GenericInner",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Container,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Container,

		Capabilities: Capabilities_Container,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generic inner declaration name replaced by the module-derived semantic name; propagate the rename through producers, consumers, generated projections, tests, fixtures and docs.",
	},
	MigrationClassification::Struct {
		ID: "Mapped_RenamePropagate_Modality_GenericInner",

		Family: TypeFamily::Enum::Modality,

		Category: TypeCategory::Enum::Modality,

		MetaType: MetaType::Enum::Modality,

		Roles: Roles_Modality,

		Capabilities: Capabilities_Modality,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generic inner declaration name replaced by the module-derived semantic name; propagate the rename through producers, consumers, generated projections, tests, fixtures and docs.",
	},
	MigrationClassification::Struct {
		ID: "Reviewed_Unchanged_Container",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Container,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Container,

		Capabilities: Capabilities_Container,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "Semantic classification reviewed: Structure family / Container category; canonical name and path unchanged (no rename required by the Container/Carrier conversion).",
	},
	MigrationClassification::Struct {
		ID: "Reviewed_Unchanged_Process",

		Family: TypeFamily::Enum::Process,

		Category: TypeCategory::Enum::Process,

		MetaType: MetaType::Enum::Process,

		Roles: Roles_Process,

		Capabilities: Capabilities_Process,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "Semantic classification reviewed: Process family / Process category; canonical name and path unchanged (no rename required by the Container/Carrier conversion).",
	},
	MigrationClassification::Struct {
		ID: "Reviewed_Unchanged_Event",

		Family: TypeFamily::Enum::Event,

		Category: TypeCategory::Enum::Event,

		MetaType: MetaType::Enum::Event,

		Roles: Roles_Event,

		Capabilities: Capabilities_Event,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "Semantic classification reviewed: Event family / Event category; canonical name and path unchanged (no rename required by the Container/Carrier conversion).",
	},
	MigrationClassification::Struct {
		ID: "Mapped_RenamePropagate_State_GenericInner",

		Family: TypeFamily::Enum::State,

		Category: TypeCategory::Enum::State,

		MetaType: MetaType::Enum::State,

		Roles: Roles_State,

		Capabilities: Capabilities_State,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generic inner declaration name replaced by the module-derived semantic name; propagate the rename through producers, consumers, generated projections, tests, fixtures and docs.",
	},
	MigrationClassification::Struct {
		ID: "Mapped_RenamePropagate_Report_GenericInner",

		Family: TypeFamily::Enum::Information,

		Category: TypeCategory::Enum::Report,

		MetaType: MetaType::Enum::Information,

		Roles: Roles_Information,

		Capabilities: Capabilities_Information,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generic inner declaration name replaced by the module-derived semantic name; propagate the rename through producers, consumers, generated projections, tests, fixtures and docs.",
	},
	MigrationClassification::Struct {
		ID: "Mapped_RenamePropagate_Process_GenericInner",

		Family: TypeFamily::Enum::Process,

		Category: TypeCategory::Enum::Process,

		MetaType: MetaType::Enum::Process,

		Roles: Roles_Process,

		Capabilities: Capabilities_Process,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generic inner declaration name replaced by the module-derived semantic name; propagate the rename through producers, consumers, generated projections, tests, fixtures and docs.",
	},
	MigrationClassification::Struct {
		ID: "Mapped_RenamePropagate_Storage_GenericInner",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Storage,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generic inner declaration name replaced by the module-derived semantic name; propagate the rename through producers, consumers, generated projections, tests, fixtures and docs.",
	},
	MigrationClassification::Struct {
		ID: "Mapped_RenamePropagate_Function_GenericInner",

		Family: TypeFamily::Enum::Function,

		Category: TypeCategory::Enum::Function,

		MetaType: MetaType::Enum::Function,

		Roles: Roles_Function,

		Capabilities: Capabilities_Function,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generic inner declaration name replaced by the module-derived semantic name; propagate the rename through producers, consumers, generated projections, tests, fixtures and docs.",
	},
	MigrationClassification::Struct {
		ID: "Mapped_RenamePropagate_Message_GenericInner",

		Family: TypeFamily::Enum::Information,

		Category: TypeCategory::Enum::Message,

		MetaType: MetaType::Enum::Information,

		Roles: Roles_Information,

		Capabilities: Capabilities_Information,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generic inner declaration name replaced by the module-derived semantic name; propagate the rename through producers, consumers, generated projections, tests, fixtures and docs.",
	},
	MigrationClassification::Struct {
		ID: "Mapped_RenamePropagate_Channel_GenericInner",

		Family: TypeFamily::Enum::Process,

		Category: TypeCategory::Enum::Channel,

		MetaType: MetaType::Enum::Process,

		Roles: Roles_Channel,

		Capabilities: Capabilities_Channel,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generic inner declaration name replaced by the module-derived semantic name; propagate the rename through producers, consumers, generated projections, tests, fixtures and docs.",
	},
	MigrationClassification::Struct {
		ID: "Mapped_RenamePropagate_Atom_GenericInner",

		Family: TypeFamily::Enum::Entity,

		Category: TypeCategory::Enum::Atom,

		MetaType: MetaType::Enum::Entity,

		Roles: Roles_Entity,

		Capabilities: Capabilities_Entity,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generic inner declaration name replaced by the module-derived semantic name; propagate the rename through producers, consumers, generated projections, tests, fixtures and docs.",
	},
	MigrationClassification::Struct {
		ID: "Mapped_RenamePropagate_Event_GenericInner",

		Family: TypeFamily::Enum::Event,

		Category: TypeCategory::Enum::Event,

		MetaType: MetaType::Enum::Event,

		Roles: Roles_Event,

		Capabilities: Capabilities_Event,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generic inner declaration name replaced by the module-derived semantic name; propagate the rename through producers, consumers, generated projections, tests, fixtures and docs.",
	},
	MigrationClassification::Struct {
		ID: "Mapped_RenamePropagate_Constraint_GenericInner",

		Family: TypeFamily::Enum::Constraint,

		Category: TypeCategory::Enum::Constraint,

		MetaType: MetaType::Enum::Constraint,

		Roles: Roles_Constraint,

		Capabilities: Capabilities_Constraint,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generic inner declaration name replaced by the module-derived semantic name; propagate the rename through producers, consumers, generated projections, tests, fixtures and docs.",
	},
	MigrationClassification::Struct {
		ID: "Mapped_RenamePropagate_Warning_GenericInner",

		Family: TypeFamily::Enum::Information,

		Category: TypeCategory::Enum::Warning,

		MetaType: MetaType::Enum::Information,

		Roles: Roles_Information,

		Capabilities: Capabilities_Information,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generic inner declaration name replaced by the module-derived semantic name; propagate the rename through producers, consumers, generated projections, tests, fixtures and docs.",
	},
	MigrationClassification::Struct {
		ID: "Mapped_RenamePropagate_Context_GenericInner",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Context,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generic inner declaration name replaced by the module-derived semantic name; propagate the rename through producers, consumers, generated projections, tests, fixtures and docs.",
	},
	MigrationClassification::Struct {
		ID: "Reviewed_Unchanged_Report",

		Family: TypeFamily::Enum::Information,

		Category: TypeCategory::Enum::Report,

		MetaType: MetaType::Enum::Information,

		Roles: Roles_Information,

		Capabilities: Capabilities_Information,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "Semantic classification reviewed: Information family / Report category; canonical name and path unchanged (no rename required by the Container/Carrier conversion).",
	},
	MigrationClassification::Struct {
		ID: "Reviewed_Unchanged_Modality",

		Family: TypeFamily::Enum::Modality,

		Category: TypeCategory::Enum::Modality,

		MetaType: MetaType::Enum::Modality,

		Roles: Roles_Modality,

		Capabilities: Capabilities_Modality,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "Semantic classification reviewed: Modality family / Modality category; canonical name and path unchanged (no rename required by the Container/Carrier conversion).",
	},
	MigrationClassification::Struct {
		ID: "Reviewed_Unchanged_State",

		Family: TypeFamily::Enum::State,

		Category: TypeCategory::Enum::State,

		MetaType: MetaType::Enum::State,

		Roles: Roles_State,

		Capabilities: Capabilities_State,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "Semantic classification reviewed: State family / State category; canonical name and path unchanged (no rename required by the Container/Carrier conversion).",
	},
	MigrationClassification::Struct {
		ID: "Reviewed_Unchanged_Message",

		Family: TypeFamily::Enum::Information,

		Category: TypeCategory::Enum::Message,

		MetaType: MetaType::Enum::Information,

		Roles: Roles_Information,

		Capabilities: Capabilities_Information,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "Semantic classification reviewed: Information family / Message category; canonical name and path unchanged (no rename required by the Container/Carrier conversion).",
	},
	MigrationClassification::Struct {
		ID: "Reviewed_Unchanged_Slot",

		Family: TypeFamily::Enum::Property,

		Category: TypeCategory::Enum::Slot,

		MetaType: MetaType::Enum::Property,

		Roles: Roles_Property,

		Capabilities: Capabilities_Property,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "Semantic classification reviewed: Property family / Slot category; canonical name and path unchanged (no rename required by the Container/Carrier conversion).",
	},
	MigrationClassification::Struct {
		ID: "Reviewed_Unchanged_Atom",

		Family: TypeFamily::Enum::Entity,

		Category: TypeCategory::Enum::Atom,

		MetaType: MetaType::Enum::Entity,

		Roles: Roles_Entity,

		Capabilities: Capabilities_Entity,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "Semantic classification reviewed: Entity family / Atom category; canonical name and path unchanged (no rename required by the Container/Carrier conversion).",
	},
	MigrationClassification::Struct {
		ID: "Reviewed_Unchanged_Property",

		Family: TypeFamily::Enum::Property,

		Category: TypeCategory::Enum::Property,

		MetaType: MetaType::Enum::Property,

		Roles: Roles_Property,

		Capabilities: Capabilities_Property,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "Semantic classification reviewed: Property family / Property category; canonical name and path unchanged (no rename required by the Container/Carrier conversion).",
	},
	MigrationClassification::Struct {
		ID: "Mapped_RenamePropagate_Collection_GenericInner",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Collection,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generic inner declaration name replaced by the module-derived semantic name; propagate the rename through producers, consumers, generated projections, tests, fixtures and docs.",
	},
	MigrationClassification::Struct {
		ID: "Reviewed_Unchanged_Signal",

		Family: TypeFamily::Enum::Information,

		Category: TypeCategory::Enum::Signal,

		MetaType: MetaType::Enum::Information,

		Roles: Roles_Information,

		Capabilities: Capabilities_Information,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "Semantic classification reviewed: Information family / Signal category; canonical name and path unchanged (no rename required by the Container/Carrier conversion).",
	},
	MigrationClassification::Struct {
		ID: "Mapped_RenamePropagate_Registry_GenericInner",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Registry,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generic inner declaration name replaced by the module-derived semantic name; propagate the rename through producers, consumers, generated projections, tests, fixtures and docs.",
	},
	MigrationClassification::Struct {
		ID: "Mapped_RenamePropagate_Property_GenericInner",

		Family: TypeFamily::Enum::Property,

		Category: TypeCategory::Enum::Property,

		MetaType: MetaType::Enum::Property,

		Roles: Roles_Property,

		Capabilities: Capabilities_Property,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generic inner declaration name replaced by the module-derived semantic name; propagate the rename through producers, consumers, generated projections, tests, fixtures and docs.",
	},
	MigrationClassification::Struct {
		ID: "Reviewed_Unchanged_Information",

		Family: TypeFamily::Enum::Information,

		Category: TypeCategory::Enum::Information,

		MetaType: MetaType::Enum::Information,

		Roles: Roles_Information,

		Capabilities: Capabilities_Information,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "Semantic classification reviewed: Information family / Information category; canonical name and path unchanged (no rename required by the Container/Carrier conversion).",
	},
	MigrationClassification::Struct {
		ID: "Reviewed_Unchanged_Constraint",

		Family: TypeFamily::Enum::Constraint,

		Category: TypeCategory::Enum::Constraint,

		MetaType: MetaType::Enum::Constraint,

		Roles: Roles_Constraint,

		Capabilities: Capabilities_Constraint,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "Semantic classification reviewed: Constraint family / Constraint category; canonical name and path unchanged (no rename required by the Container/Carrier conversion).",
	},
	MigrationClassification::Struct {
		ID: "Test_Reviewed_Container",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Container,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Container,

		Capabilities: Capabilities_Container,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "Test-only declaration; behavioral coverage retained and converted to type-system behavior contracts.",
	},
	MigrationClassification::Struct {
		ID: "Reviewed_Unchanged_Function",

		Family: TypeFamily::Enum::Function,

		Category: TypeCategory::Enum::Function,

		MetaType: MetaType::Enum::Function,

		Roles: Roles_Function,

		Capabilities: Capabilities_Function,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "Semantic classification reviewed: Function family / Function category; canonical name and path unchanged (no rename required by the Container/Carrier conversion).",
	},
	MigrationClassification::Struct {
		ID: "Mapped_RenamePropagate_Container_FullWord",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Container,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Container,

		Capabilities: Capabilities_Container,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Full-word naming normalization; propagate the rename through producers, consumers, generated projections, tests, fixtures and docs.",
	},
	MigrationClassification::Struct {
		ID: "Test_RenamePropagate_Container_GenericInner",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Container,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Container,

		Capabilities: Capabilities_Container,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Test-only declaration rename (GenericInner); update tests and fixtures together.",
	},
	MigrationClassification::Struct {
		ID: "External_Reviewed_Message",

		Family: TypeFamily::Enum::Information,

		Category: TypeCategory::Enum::Message,

		MetaType: MetaType::Enum::Information,

		Roles: Roles_Information,

		Capabilities: Capabilities_Information,

		Compatibility: CompatibilityRequirement::Enum::PreserveExternal,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "External/upstream name preserved verbatim; not renamed.",
	},
	MigrationClassification::Struct {
		ID: "Reviewed_Unchanged_Channel",

		Family: TypeFamily::Enum::Process,

		Category: TypeCategory::Enum::Channel,

		MetaType: MetaType::Enum::Process,

		Roles: Roles_Channel,

		Capabilities: Capabilities_Channel,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "Semantic classification reviewed: Process family / Channel category; canonical name and path unchanged (no rename required by the Container/Carrier conversion).",
	},
	MigrationClassification::Struct {
		ID: "Mapped_RenamePropagate_Semantic_GenericInner",

		Family: TypeFamily::Enum::Semantic,

		Category: TypeCategory::Enum::Semantic,

		MetaType: MetaType::Enum::Semantic,

		Roles: Roles_Semantic,

		Capabilities: Capabilities_Semantic,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generic inner declaration name replaced by the module-derived semantic name; propagate the rename through producers, consumers, generated projections, tests, fixtures and docs.",
	},
	MigrationClassification::Struct {
		ID: "Reviewed_Unchanged_Group",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Group,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "Semantic classification reviewed: Structure family / Group category; canonical name and path unchanged (no rename required by the Container/Carrier conversion).",
	},
	MigrationClassification::Struct {
		ID: "Generated_RegenerateProjection_Atom",

		Family: TypeFamily::Enum::Entity,

		Category: TypeCategory::Enum::Atom,

		MetaType: MetaType::Enum::Entity,

		Roles: Roles_Entity,

		Capabilities: Capabilities_Entity,

		Compatibility: CompatibilityRequirement::Enum::RegenerateProjection,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generated projection; regenerate from the canonical owner/generator after migrating its schema to Container/Carrier; never hand-edit the projection.",
	},
	MigrationClassification::Struct {
		ID: "Generated_RegenerateProjection_Message",

		Family: TypeFamily::Enum::Information,

		Category: TypeCategory::Enum::Message,

		MetaType: MetaType::Enum::Information,

		Roles: Roles_Information,

		Capabilities: Capabilities_Information,

		Compatibility: CompatibilityRequirement::Enum::RegenerateProjection,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generated projection; regenerate from the canonical owner/generator after migrating its schema to Container/Carrier; never hand-edit the projection.",
	},
	MigrationClassification::Struct {
		ID: "Generated_RegenerateProjection_Property",

		Family: TypeFamily::Enum::Property,

		Category: TypeCategory::Enum::Property,

		MetaType: MetaType::Enum::Property,

		Roles: Roles_Property,

		Capabilities: Capabilities_Property,

		Compatibility: CompatibilityRequirement::Enum::RegenerateProjection,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generated projection; regenerate from the canonical owner/generator after migrating its schema to Container/Carrier; never hand-edit the projection.",
	},
	MigrationClassification::Struct {
		ID: "Generated_RegenerateProjection_Channel",

		Family: TypeFamily::Enum::Process,

		Category: TypeCategory::Enum::Channel,

		MetaType: MetaType::Enum::Process,

		Roles: Roles_Channel,

		Capabilities: Capabilities_Channel,

		Compatibility: CompatibilityRequirement::Enum::RegenerateProjection,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generated projection; regenerate from the canonical owner/generator after migrating its schema to Container/Carrier; never hand-edit the projection.",
	},
	MigrationClassification::Struct {
		ID: "Generated_RegenerateProjection_Container",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Container,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Container,

		Capabilities: Capabilities_Container,

		Compatibility: CompatibilityRequirement::Enum::RegenerateProjection,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generated projection; regenerate from the canonical owner/generator after migrating its schema to Container/Carrier; never hand-edit the projection.",
	},
	MigrationClassification::Struct {
		ID: "Generated_RegenerateProjection_Constraint",

		Family: TypeFamily::Enum::Constraint,

		Category: TypeCategory::Enum::Constraint,

		MetaType: MetaType::Enum::Constraint,

		Roles: Roles_Constraint,

		Capabilities: Capabilities_Constraint,

		Compatibility: CompatibilityRequirement::Enum::RegenerateProjection,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generated projection; regenerate from the canonical owner/generator after migrating its schema to Container/Carrier; never hand-edit the projection.",
	},
	MigrationClassification::Struct {
		ID: "Generated_RegenerateProjection_Relation",

		Family: TypeFamily::Enum::Relation,

		Category: TypeCategory::Enum::Relation,

		MetaType: MetaType::Enum::Relation,

		Roles: Roles_Relation,

		Capabilities: Capabilities_Relation,

		Compatibility: CompatibilityRequirement::Enum::RegenerateProjection,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generated projection; regenerate from the canonical owner/generator after migrating its schema to Container/Carrier; never hand-edit the projection.",
	},
	MigrationClassification::Struct {
		ID: "Reviewed_Unchanged_Storage",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Storage,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "Semantic classification reviewed: Structure family / Storage category; canonical name and path unchanged (no rename required by the Container/Carrier conversion).",
	},
	MigrationClassification::Struct {
		ID: "Reviewed_Unchanged_Relation",

		Family: TypeFamily::Enum::Relation,

		Category: TypeCategory::Enum::Relation,

		MetaType: MetaType::Enum::Relation,

		Roles: Roles_Relation,

		Capabilities: Capabilities_Relation,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "Semantic classification reviewed: Relation family / Relation category; canonical name and path unchanged (no rename required by the Container/Carrier conversion).",
	},
	MigrationClassification::Struct {
		ID: "Reviewed_Unchanged_Registry",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Registry,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "Semantic classification reviewed: Structure family / Registry category; canonical name and path unchanged (no rename required by the Container/Carrier conversion).",
	},
	MigrationClassification::Struct {
		ID: "Reviewed_Unchanged_Collection",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Collection,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "Semantic classification reviewed: Structure family / Collection category; canonical name and path unchanged (no rename required by the Container/Carrier conversion).",
	},
	MigrationClassification::Struct {
		ID: "Reviewed_Unchanged_Namespace",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Namespace,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "Semantic classification reviewed: Structure family / Namespace category; canonical name and path unchanged (no rename required by the Container/Carrier conversion).",
	},
	MigrationClassification::Struct {
		ID: "Reviewed_Unchanged_Notification",

		Family: TypeFamily::Enum::Information,

		Category: TypeCategory::Enum::Notification,

		MetaType: MetaType::Enum::Information,

		Roles: Roles_Information,

		Capabilities: Capabilities_Information,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "Semantic classification reviewed: Information family / Notification category; canonical name and path unchanged (no rename required by the Container/Carrier conversion).",
	},
	MigrationClassification::Struct {
		ID: "Mapped_RenamePropagate_Message_FullWord",

		Family: TypeFamily::Enum::Information,

		Category: TypeCategory::Enum::Message,

		MetaType: MetaType::Enum::Information,

		Roles: Roles_Information,

		Capabilities: Capabilities_Information,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Full-word naming normalization; propagate the rename through producers, consumers, generated projections, tests, fixtures and docs.",
	},
	MigrationClassification::Struct {
		ID: "Test_Reviewed_Storage",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Storage,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "Test-only declaration; behavioral coverage retained and converted to type-system behavior contracts.",
	},
	MigrationClassification::Struct {
		ID: "Test_Reviewed_Channel",

		Family: TypeFamily::Enum::Process,

		Category: TypeCategory::Enum::Channel,

		MetaType: MetaType::Enum::Process,

		Roles: Roles_Channel,

		Capabilities: Capabilities_Channel,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "Test-only declaration; behavioral coverage retained and converted to type-system behavior contracts.",
	},
	MigrationClassification::Struct {
		ID: "Test_Reviewed_Function",

		Family: TypeFamily::Enum::Function,

		Category: TypeCategory::Enum::Function,

		MetaType: MetaType::Enum::Function,

		Roles: Roles_Function,

		Capabilities: Capabilities_Function,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "Test-only declaration; behavioral coverage retained and converted to type-system behavior contracts.",
	},
	MigrationClassification::Struct {
		ID: "Test_Reviewed_Event",

		Family: TypeFamily::Enum::Event,

		Category: TypeCategory::Enum::Event,

		MetaType: MetaType::Enum::Event,

		Roles: Roles_Event,

		Capabilities: Capabilities_Event,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "Test-only declaration; behavioral coverage retained and converted to type-system behavior contracts.",
	},
	MigrationClassification::Struct {
		ID: "Test_Reviewed_Report",

		Family: TypeFamily::Enum::Information,

		Category: TypeCategory::Enum::Report,

		MetaType: MetaType::Enum::Information,

		Roles: Roles_Information,

		Capabilities: Capabilities_Information,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "Test-only declaration; behavioral coverage retained and converted to type-system behavior contracts.",
	},
	MigrationClassification::Struct {
		ID: "Test_Reviewed_Constraint",

		Family: TypeFamily::Enum::Constraint,

		Category: TypeCategory::Enum::Constraint,

		MetaType: MetaType::Enum::Constraint,

		Roles: Roles_Constraint,

		Capabilities: Capabilities_Constraint,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "Test-only declaration; behavioral coverage retained and converted to type-system behavior contracts.",
	},
	MigrationClassification::Struct {
		ID: "Test_Reviewed_Atom",

		Family: TypeFamily::Enum::Entity,

		Category: TypeCategory::Enum::Atom,

		MetaType: MetaType::Enum::Entity,

		Roles: Roles_Entity,

		Capabilities: Capabilities_Entity,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "Test-only declaration; behavioral coverage retained and converted to type-system behavior contracts.",
	},
	MigrationClassification::Struct {
		ID: "Test_Reviewed_Field",

		Family: TypeFamily::Enum::Property,

		Category: TypeCategory::Enum::Field,

		MetaType: MetaType::Enum::Property,

		Roles: Roles_Property,

		Capabilities: Capabilities_Property,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "Test-only declaration; behavioral coverage retained and converted to type-system behavior contracts.",
	},
	MigrationClassification::Struct {
		ID: "Reviewed_Unchanged_Graph",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Graph,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "Semantic classification reviewed: Structure family / Graph category; canonical name and path unchanged (no rename required by the Container/Carrier conversion).",
	},
	MigrationClassification::Struct {
		ID: "Reviewed_Unchanged_Schema",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Schema,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "Semantic classification reviewed: Structure family / Schema category; canonical name and path unchanged (no rename required by the Container/Carrier conversion).",
	},
	MigrationClassification::Struct {
		ID: "Reviewed_Unchanged_Field",

		Family: TypeFamily::Enum::Property,

		Category: TypeCategory::Enum::Field,

		MetaType: MetaType::Enum::Property,

		Roles: Roles_Property,

		Capabilities: Capabilities_Property,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "Semantic classification reviewed: Property family / Field category; canonical name and path unchanged (no rename required by the Container/Carrier conversion).",
	},
	MigrationClassification::Struct {
		ID: "Mapped_RenamePropagate_Relation_GenericInner",

		Family: TypeFamily::Enum::Relation,

		Category: TypeCategory::Enum::Relation,

		MetaType: MetaType::Enum::Relation,

		Roles: Roles_Relation,

		Capabilities: Capabilities_Relation,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generic inner declaration name replaced by the module-derived semantic name; propagate the rename through producers, consumers, generated projections, tests, fixtures and docs.",
	},
	MigrationClassification::Struct {
		ID: "Mapped_RenamePropagate_Signal_GenericInner",

		Family: TypeFamily::Enum::Information,

		Category: TypeCategory::Enum::Signal,

		MetaType: MetaType::Enum::Information,

		Roles: Roles_Information,

		Capabilities: Capabilities_Information,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generic inner declaration name replaced by the module-derived semantic name; propagate the rename through producers, consumers, generated projections, tests, fixtures and docs.",
	},
	MigrationClassification::Struct {
		ID: "Mapped_RenamePropagate_Information_GenericInner",

		Family: TypeFamily::Enum::Information,

		Category: TypeCategory::Enum::Information,

		MetaType: MetaType::Enum::Information,

		Roles: Roles_Information,

		Capabilities: Capabilities_Information,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generic inner declaration name replaced by the module-derived semantic name; propagate the rename through producers, consumers, generated projections, tests, fixtures and docs.",
	},
	MigrationClassification::Struct {
		ID: "Mapped_RenamePropagate_Scope_GenericInner",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Scope,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generic inner declaration name replaced by the module-derived semantic name; propagate the rename through producers, consumers, generated projections, tests, fixtures and docs.",
	},
	MigrationClassification::Struct {
		ID: "Mapped_RenamePropagate_Schema_GenericInner",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Schema,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generic inner declaration name replaced by the module-derived semantic name; propagate the rename through producers, consumers, generated projections, tests, fixtures and docs.",
	},
	MigrationClassification::Struct {
		ID: "Generated_RegenerateProjection_Information",

		Family: TypeFamily::Enum::Information,

		Category: TypeCategory::Enum::Information,

		MetaType: MetaType::Enum::Information,

		Roles: Roles_Information,

		Capabilities: Capabilities_Information,

		Compatibility: CompatibilityRequirement::Enum::RegenerateProjection,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generated projection; regenerate from the canonical owner/generator after migrating its schema to Container/Carrier; never hand-edit the projection.",
	},
	MigrationClassification::Struct {
		ID: "Generated_RegenerateProjection_Semantic",

		Family: TypeFamily::Enum::Semantic,

		Category: TypeCategory::Enum::Semantic,

		MetaType: MetaType::Enum::Semantic,

		Roles: Roles_Semantic,

		Capabilities: Capabilities_Semantic,

		Compatibility: CompatibilityRequirement::Enum::RegenerateProjection,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generated projection; regenerate from the canonical owner/generator after migrating its schema to Container/Carrier; never hand-edit the projection.",
	},
	MigrationClassification::Struct {
		ID: "Generated_RenamePropagate_Semantic_FullWord",

		Family: TypeFamily::Enum::Semantic,

		Category: TypeCategory::Enum::Semantic,

		MetaType: MetaType::Enum::Semantic,

		Roles: Roles_Semantic,

		Capabilities: Capabilities_Semantic,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generated projection rename (FullWord); update the generator schema and regenerate the projection from the canonical owner.",
	},
	MigrationClassification::Struct {
		ID: "Generated_RenamePropagate_Semantic_Acronym",

		Family: TypeFamily::Enum::Semantic,

		Category: TypeCategory::Enum::Semantic,

		MetaType: MetaType::Enum::Semantic,

		Roles: Roles_Semantic,

		Capabilities: Capabilities_Semantic,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generated projection rename (Acronym); update the generator schema and regenerate the projection from the canonical owner.",
	},
	MigrationClassification::Struct {
		ID: "Generated_RegenerateProjection_State",

		Family: TypeFamily::Enum::State,

		Category: TypeCategory::Enum::State,

		MetaType: MetaType::Enum::State,

		Roles: Roles_State,

		Capabilities: Capabilities_State,

		Compatibility: CompatibilityRequirement::Enum::RegenerateProjection,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generated projection; regenerate from the canonical owner/generator after migrating its schema to Container/Carrier; never hand-edit the projection.",
	},
	MigrationClassification::Struct {
		ID: "Generated_RegenerateProjection_Modality",

		Family: TypeFamily::Enum::Modality,

		Category: TypeCategory::Enum::Modality,

		MetaType: MetaType::Enum::Modality,

		Roles: Roles_Modality,

		Capabilities: Capabilities_Modality,

		Compatibility: CompatibilityRequirement::Enum::RegenerateProjection,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generated projection; regenerate from the canonical owner/generator after migrating its schema to Container/Carrier; never hand-edit the projection.",
	},
	MigrationClassification::Struct {
		ID: "Generated_RegenerateProjection_Field",

		Family: TypeFamily::Enum::Property,

		Category: TypeCategory::Enum::Field,

		MetaType: MetaType::Enum::Property,

		Roles: Roles_Property,

		Capabilities: Capabilities_Property,

		Compatibility: CompatibilityRequirement::Enum::RegenerateProjection,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generated projection; regenerate from the canonical owner/generator after migrating its schema to Container/Carrier; never hand-edit the projection.",
	},
	MigrationClassification::Struct {
		ID: "Generated_RegenerateProjection_Event",

		Family: TypeFamily::Enum::Event,

		Category: TypeCategory::Enum::Event,

		MetaType: MetaType::Enum::Event,

		Roles: Roles_Event,

		Capabilities: Capabilities_Event,

		Compatibility: CompatibilityRequirement::Enum::RegenerateProjection,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generated projection; regenerate from the canonical owner/generator after migrating its schema to Container/Carrier; never hand-edit the projection.",
	},
	MigrationClassification::Struct {
		ID: "Mapped_RenamePropagate_Group_GenericInner",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Group,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generic inner declaration name replaced by the module-derived semantic name; propagate the rename through producers, consumers, generated projections, tests, fixtures and docs.",
	},
	MigrationClassification::Struct {
		ID: "Mapped_RenamePropagate_Graph_GenericInner",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Graph,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generic inner declaration name replaced by the module-derived semantic name; propagate the rename through producers, consumers, generated projections, tests, fixtures and docs.",
	},
	MigrationClassification::Struct {
		ID: "Reviewed_Unchanged_Composite",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Composite,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "Semantic classification reviewed: Structure family / Composite category; canonical name and path unchanged (no rename required by the Container/Carrier conversion).",
	},
	MigrationClassification::Struct {
		ID: "Mapped_RenamePropagate_Function_Acronym",

		Family: TypeFamily::Enum::Function,

		Category: TypeCategory::Enum::Function,

		MetaType: MetaType::Enum::Function,

		Roles: Roles_Function,

		Capabilities: Capabilities_Function,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Canonical acronym casing normalization; propagate the rename through producers, consumers, generated projections, tests, fixtures and docs.",
	},
	MigrationClassification::Struct {
		ID: "Reviewed_Unchanged_Link",

		Family: TypeFamily::Enum::Relation,

		Category: TypeCategory::Enum::Link,

		MetaType: MetaType::Enum::Relation,

		Roles: Roles_Relation,

		Capabilities: Capabilities_Relation,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "Semantic classification reviewed: Relation family / Link category; canonical name and path unchanged (no rename required by the Container/Carrier conversion).",
	},
	MigrationClassification::Struct {
		ID: "Reviewed_Unchanged_Environment",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Environment,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "Semantic classification reviewed: Structure family / Environment category; canonical name and path unchanged (no rename required by the Container/Carrier conversion).",
	},
	MigrationClassification::Struct {
		ID: "Mapped_RenamePropagate_Field_GenericInner",

		Family: TypeFamily::Enum::Property,

		Category: TypeCategory::Enum::Field,

		MetaType: MetaType::Enum::Property,

		Roles: Roles_Property,

		Capabilities: Capabilities_Property,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generic inner declaration name replaced by the module-derived semantic name; propagate the rename through producers, consumers, generated projections, tests, fixtures and docs.",
	},
	MigrationClassification::Struct {
		ID: "Test_Reviewed_Modality",

		Family: TypeFamily::Enum::Modality,

		Category: TypeCategory::Enum::Modality,

		MetaType: MetaType::Enum::Modality,

		Roles: Roles_Modality,

		Capabilities: Capabilities_Modality,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "Test-only declaration; behavioral coverage retained and converted to type-system behavior contracts.",
	},
	MigrationClassification::Struct {
		ID: "Test_Reviewed_Instance",

		Family: TypeFamily::Enum::Entity,

		Category: TypeCategory::Enum::Instance,

		MetaType: MetaType::Enum::Entity,

		Roles: Roles_Entity,

		Capabilities: Capabilities_Entity,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "Test-only declaration; behavioral coverage retained and converted to type-system behavior contracts.",
	},
	MigrationClassification::Struct {
		ID: "Test_Reviewed_Property",

		Family: TypeFamily::Enum::Property,

		Category: TypeCategory::Enum::Property,

		MetaType: MetaType::Enum::Property,

		Roles: Roles_Property,

		Capabilities: Capabilities_Property,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "Test-only declaration; behavioral coverage retained and converted to type-system behavior contracts.",
	},
	MigrationClassification::Struct {
		ID: "Test_Reviewed_Semantic",

		Family: TypeFamily::Enum::Semantic,

		Category: TypeCategory::Enum::Semantic,

		MetaType: MetaType::Enum::Semantic,

		Roles: Roles_Semantic,

		Capabilities: Capabilities_Semantic,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "Test-only declaration; behavioral coverage retained and converted to type-system behavior contracts.",
	},
	MigrationClassification::Struct {
		ID: "Reviewed_Unchanged_BoundaryContainer",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::BoundaryContainer,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "Semantic classification reviewed: Structure family / BoundaryContainer category; canonical name and path unchanged (no rename required by the Container/Carrier conversion).",
	},
	MigrationClassification::Struct {
		ID: "Reviewed_Unchanged_Emanation",

		Family: TypeFamily::Enum::Emanation,

		Category: TypeCategory::Enum::Emanation,

		MetaType: MetaType::Enum::Emanation,

		Roles: Roles_Emanation,

		Capabilities: Capabilities_Emanation,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "Semantic classification reviewed: Emanation family / Emanation category; canonical name and path unchanged (no rename required by the Container/Carrier conversion).",
	},
	MigrationClassification::Struct {
		ID: "Reviewed_Unchanged_Semantic",

		Family: TypeFamily::Enum::Semantic,

		Category: TypeCategory::Enum::Semantic,

		MetaType: MetaType::Enum::Semantic,

		Roles: Roles_Semantic,

		Capabilities: Capabilities_Semantic,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "Semantic classification reviewed: Semantic family / Semantic category; canonical name and path unchanged (no rename required by the Container/Carrier conversion).",
	},
	MigrationClassification::Struct {
		ID: "Reviewed_Unchanged_Scope",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Scope,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "Semantic classification reviewed: Structure family / Scope category; canonical name and path unchanged (no rename required by the Container/Carrier conversion).",
	},
	MigrationClassification::Struct {
		ID: "Generated_RegenerateProjection_Function",

		Family: TypeFamily::Enum::Function,

		Category: TypeCategory::Enum::Function,

		MetaType: MetaType::Enum::Function,

		Roles: Roles_Function,

		Capabilities: Capabilities_Function,

		Compatibility: CompatibilityRequirement::Enum::RegenerateProjection,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generated projection; regenerate from the canonical owner/generator after migrating its schema to Container/Carrier; never hand-edit the projection.",
	},
	MigrationClassification::Struct {
		ID: "Generated_RenamePropagate_Container_Acronym",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Container,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Container,

		Capabilities: Capabilities_Container,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generated projection rename (Acronym); update the generator schema and regenerate the projection from the canonical owner.",
	},
	MigrationClassification::Struct {
		ID: "Generated_RegenerateProjection_Process",

		Family: TypeFamily::Enum::Process,

		Category: TypeCategory::Enum::Process,

		MetaType: MetaType::Enum::Process,

		Roles: Roles_Process,

		Capabilities: Capabilities_Process,

		Compatibility: CompatibilityRequirement::Enum::RegenerateProjection,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generated projection; regenerate from the canonical owner/generator after migrating its schema to Container/Carrier; never hand-edit the projection.",
	},
	MigrationClassification::Struct {
		ID: "Generated_RenamePropagate_Container_FullWord",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Container,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Container,

		Capabilities: Capabilities_Container,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generated projection rename (FullWord); update the generator schema and regenerate the projection from the canonical owner.",
	},
	MigrationClassification::Struct {
		ID: "Generated_RegenerateProjection_Registry",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Registry,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::RegenerateProjection,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generated projection; regenerate from the canonical owner/generator after migrating its schema to Container/Carrier; never hand-edit the projection.",
	},
	MigrationClassification::Struct {
		ID: "Generated_RegenerateProjection_Schema",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Schema,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::RegenerateProjection,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generated projection; regenerate from the canonical owner/generator after migrating its schema to Container/Carrier; never hand-edit the projection.",
	},
	MigrationClassification::Struct {
		ID: "TypeScriptProjection_Atom",

		Family: TypeFamily::Enum::Entity,

		Category: TypeCategory::Enum::Atom,

		MetaType: MetaType::Enum::Entity,

		Roles: Roles_Entity,

		Capabilities: Capabilities_Entity,

		Compatibility: CompatibilityRequirement::Enum::RegenerateProjection,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "TypeScript projection of the canonical Container/Carrier/Ontology type; regenerate from the canonical owner and keep in lockstep; no independent declaration.",
	},
	MigrationClassification::Struct {
		ID: "TypeScriptProjection_Modality",

		Family: TypeFamily::Enum::Modality,

		Category: TypeCategory::Enum::Modality,

		MetaType: MetaType::Enum::Modality,

		Roles: Roles_Modality,

		Capabilities: Capabilities_Modality,

		Compatibility: CompatibilityRequirement::Enum::RegenerateProjection,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "TypeScript projection of the canonical Container/Carrier/Ontology type; regenerate from the canonical owner and keep in lockstep; no independent declaration.",
	},
	MigrationClassification::Struct {
		ID: "TypeScriptProjection_Schema",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Schema,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::RegenerateProjection,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "TypeScript projection of the canonical Container/Carrier/Ontology type; regenerate from the canonical owner and keep in lockstep; no independent declaration.",
	},
	MigrationClassification::Struct {
		ID: "Mapped_RenamePropagate_Container_ModuleQualified",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Container,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Container,

		Capabilities: Capabilities_Container,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generic declaration name qualified by its owning module; propagate the rename through producers, consumers, generated projections, tests, fixtures and docs.",
	},
	MigrationClassification::Struct {
		ID: "TypeScriptProjection_Universal",

		Family: TypeFamily::Enum::Entity,

		Category: TypeCategory::Enum::Universal,

		MetaType: MetaType::Enum::Entity,

		Roles: Roles_Entity,

		Capabilities: Capabilities_Entity,

		Compatibility: CompatibilityRequirement::Enum::RegenerateProjection,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "TypeScript projection of the canonical Container/Carrier/Ontology type; regenerate from the canonical owner and keep in lockstep; no independent declaration.",
	},
	MigrationClassification::Struct {
		ID: "TypeScriptProjection_Collection",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Collection,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::RegenerateProjection,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "TypeScript projection of the canonical Container/Carrier/Ontology type; regenerate from the canonical owner and keep in lockstep; no independent declaration.",
	},
	MigrationClassification::Struct {
		ID: "TypeScriptProjection_Semantic",

		Family: TypeFamily::Enum::Semantic,

		Category: TypeCategory::Enum::Semantic,

		MetaType: MetaType::Enum::Semantic,

		Roles: Roles_Semantic,

		Capabilities: Capabilities_Semantic,

		Compatibility: CompatibilityRequirement::Enum::RegenerateProjection,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "TypeScript projection of the canonical Container/Carrier/Ontology type; regenerate from the canonical owner and keep in lockstep; no independent declaration.",
	},
	MigrationClassification::Struct {
		ID: "TypeScriptProjection_Channel",

		Family: TypeFamily::Enum::Process,

		Category: TypeCategory::Enum::Channel,

		MetaType: MetaType::Enum::Process,

		Roles: Roles_Channel,

		Capabilities: Capabilities_Channel,

		Compatibility: CompatibilityRequirement::Enum::RegenerateProjection,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "TypeScript projection of the canonical Container/Carrier/Ontology type; regenerate from the canonical owner and keep in lockstep; no independent declaration.",
	},
	MigrationClassification::Struct {
		ID: "Mapped_RenamePropagate_Channel_ModuleQualified",

		Family: TypeFamily::Enum::Process,

		Category: TypeCategory::Enum::Channel,

		MetaType: MetaType::Enum::Process,

		Roles: Roles_Channel,

		Capabilities: Capabilities_Channel,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generic declaration name qualified by its owning module; propagate the rename through producers, consumers, generated projections, tests, fixtures and docs.",
	},
	MigrationClassification::Struct {
		ID: "TypeScriptProjection_Notice",

		Family: TypeFamily::Enum::Information,

		Category: TypeCategory::Enum::Notice,

		MetaType: MetaType::Enum::Information,

		Roles: Roles_Notice,

		Capabilities: Capabilities_Notice,

		Compatibility: CompatibilityRequirement::Enum::RegenerateProjection,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "TypeScript projection of the canonical Container/Carrier/Ontology type; regenerate from the canonical owner and keep in lockstep; no independent declaration.",
	},
	MigrationClassification::Struct {
		ID: "TypeScriptProjection_Container",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Container,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Container,

		Capabilities: Capabilities_Container,

		Compatibility: CompatibilityRequirement::Enum::RegenerateProjection,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "TypeScript projection of the canonical Container/Carrier/Ontology type; regenerate from the canonical owner and keep in lockstep; no independent declaration.",
	},
	MigrationClassification::Struct {
		ID: "Mapped_RenamePropagate_Relation_ModuleQualified",

		Family: TypeFamily::Enum::Relation,

		Category: TypeCategory::Enum::Relation,

		MetaType: MetaType::Enum::Relation,

		Roles: Roles_Relation,

		Capabilities: Capabilities_Relation,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generic declaration name qualified by its owning module; propagate the rename through producers, consumers, generated projections, tests, fixtures and docs.",
	},
	MigrationClassification::Struct {
		ID: "Mapped_RenamePropagate_Semantic_Acronym",

		Family: TypeFamily::Enum::Semantic,

		Category: TypeCategory::Enum::Semantic,

		MetaType: MetaType::Enum::Semantic,

		Roles: Roles_Semantic,

		Capabilities: Capabilities_Semantic,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Canonical acronym casing normalization; propagate the rename through producers, consumers, generated projections, tests, fixtures and docs.",
	},
	MigrationClassification::Struct {
		ID: "TypeScriptProjection_State",

		Family: TypeFamily::Enum::State,

		Category: TypeCategory::Enum::State,

		MetaType: MetaType::Enum::State,

		Roles: Roles_State,

		Capabilities: Capabilities_State,

		Compatibility: CompatibilityRequirement::Enum::RegenerateProjection,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "TypeScript projection of the canonical Container/Carrier/Ontology type; regenerate from the canonical owner and keep in lockstep; no independent declaration.",
	},
	MigrationClassification::Struct {
		ID: "TypeScriptProjection_Entity",

		Family: TypeFamily::Enum::Entity,

		Category: TypeCategory::Enum::Entity,

		MetaType: MetaType::Enum::Entity,

		Roles: Roles_Entity,

		Capabilities: Capabilities_Entity,

		Compatibility: CompatibilityRequirement::Enum::RegenerateProjection,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "TypeScript projection of the canonical Container/Carrier/Ontology type; regenerate from the canonical owner and keep in lockstep; no independent declaration.",
	},
	MigrationClassification::Struct {
		ID: "TypeScriptProjection_Facet",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Facet,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::RegenerateProjection,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "TypeScript projection of the canonical Container/Carrier/Ontology type; regenerate from the canonical owner and keep in lockstep; no independent declaration.",
	},
	MigrationClassification::Struct {
		ID: "Mapped_RenamePropagate_Collection_ModuleQualified",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Collection,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generic declaration name qualified by its owning module; propagate the rename through producers, consumers, generated projections, tests, fixtures and docs.",
	},
	MigrationClassification::Struct {
		ID: "TypeScriptProjection_Graph",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Graph,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::RegenerateProjection,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "TypeScript projection of the canonical Container/Carrier/Ontology type; regenerate from the canonical owner and keep in lockstep; no independent declaration.",
	},
	MigrationClassification::Struct {
		ID: "TypeScriptProjection_Property",

		Family: TypeFamily::Enum::Property,

		Category: TypeCategory::Enum::Property,

		MetaType: MetaType::Enum::Property,

		Roles: Roles_Property,

		Capabilities: Capabilities_Property,

		Compatibility: CompatibilityRequirement::Enum::RegenerateProjection,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "TypeScript projection of the canonical Container/Carrier/Ontology type; regenerate from the canonical owner and keep in lockstep; no independent declaration.",
	},
	MigrationClassification::Struct {
		ID: "TypeScriptProjection_Constraint",

		Family: TypeFamily::Enum::Constraint,

		Category: TypeCategory::Enum::Constraint,

		MetaType: MetaType::Enum::Constraint,

		Roles: Roles_Constraint,

		Capabilities: Capabilities_Constraint,

		Compatibility: CompatibilityRequirement::Enum::RegenerateProjection,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "TypeScript projection of the canonical Container/Carrier/Ontology type; regenerate from the canonical owner and keep in lockstep; no independent declaration.",
	},
	MigrationClassification::Struct {
		ID: "TypeScriptProjection_Link",

		Family: TypeFamily::Enum::Relation,

		Category: TypeCategory::Enum::Link,

		MetaType: MetaType::Enum::Relation,

		Roles: Roles_Relation,

		Capabilities: Capabilities_Relation,

		Compatibility: CompatibilityRequirement::Enum::RegenerateProjection,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "TypeScript projection of the canonical Container/Carrier/Ontology type; regenerate from the canonical owner and keep in lockstep; no independent declaration.",
	},
	MigrationClassification::Struct {
		ID: "TypeScriptProjection_Placeholder",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Placeholder,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::RegenerateProjection,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "TypeScript projection of the canonical Container/Carrier/Ontology type; regenerate from the canonical owner and keep in lockstep; no independent declaration.",
	},
	MigrationClassification::Struct {
		ID: "TypeScriptProjection_Field",

		Family: TypeFamily::Enum::Property,

		Category: TypeCategory::Enum::Field,

		MetaType: MetaType::Enum::Property,

		Roles: Roles_Property,

		Capabilities: Capabilities_Property,

		Compatibility: CompatibilityRequirement::Enum::RegenerateProjection,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "TypeScript projection of the canonical Container/Carrier/Ontology type; regenerate from the canonical owner and keep in lockstep; no independent declaration.",
	},
	MigrationClassification::Struct {
		ID: "TypeScriptProjection_Slot",

		Family: TypeFamily::Enum::Property,

		Category: TypeCategory::Enum::Slot,

		MetaType: MetaType::Enum::Property,

		Roles: Roles_Property,

		Capabilities: Capabilities_Property,

		Compatibility: CompatibilityRequirement::Enum::RegenerateProjection,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "TypeScript projection of the canonical Container/Carrier/Ontology type; regenerate from the canonical owner and keep in lockstep; no independent declaration.",
	},
	MigrationClassification::Struct {
		ID: "Mapped_RenamePropagate_Field_ModuleQualified",

		Family: TypeFamily::Enum::Property,

		Category: TypeCategory::Enum::Field,

		MetaType: MetaType::Enum::Property,

		Roles: Roles_Property,

		Capabilities: Capabilities_Property,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generic declaration name qualified by its owning module; propagate the rename through producers, consumers, generated projections, tests, fixtures and docs.",
	},
	MigrationClassification::Struct {
		ID: "TypeScriptProjection_Instance",

		Family: TypeFamily::Enum::Entity,

		Category: TypeCategory::Enum::Instance,

		MetaType: MetaType::Enum::Entity,

		Roles: Roles_Entity,

		Capabilities: Capabilities_Entity,

		Compatibility: CompatibilityRequirement::Enum::RegenerateProjection,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "TypeScript projection of the canonical Container/Carrier/Ontology type; regenerate from the canonical owner and keep in lockstep; no independent declaration.",
	},
	MigrationClassification::Struct {
		ID: "TypeScriptProjection_Registry",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Registry,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::RegenerateProjection,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "TypeScript projection of the canonical Container/Carrier/Ontology type; regenerate from the canonical owner and keep in lockstep; no independent declaration.",
	},
	MigrationClassification::Struct {
		ID: "Mapped_RenamePropagate_Declaration_GenericInner",

		Family: TypeFamily::Enum::Information,

		Category: TypeCategory::Enum::Declaration,

		MetaType: MetaType::Enum::Information,

		Roles: Roles_Information,

		Capabilities: Capabilities_Information,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generic inner declaration name replaced by the module-derived semantic name; propagate the rename through producers, consumers, generated projections, tests, fixtures and docs.",
	},
	MigrationClassification::Struct {
		ID: "Mapped_RenamePropagate_Link_GenericInner",

		Family: TypeFamily::Enum::Relation,

		Category: TypeCategory::Enum::Link,

		MetaType: MetaType::Enum::Relation,

		Roles: Roles_Relation,

		Capabilities: Capabilities_Relation,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generic inner declaration name replaced by the module-derived semantic name; propagate the rename through producers, consumers, generated projections, tests, fixtures and docs.",
	},
	MigrationClassification::Struct {
		ID: "Mapped_RenamePropagate_Namespace_GenericInner",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Namespace,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generic inner declaration name replaced by the module-derived semantic name; propagate the rename through producers, consumers, generated projections, tests, fixtures and docs.",
	},
	MigrationClassification::Struct {
		ID: "Mapped_RenamePropagate_Environment_GenericInner",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Environment,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generic inner declaration name replaced by the module-derived semantic name; propagate the rename through producers, consumers, generated projections, tests, fixtures and docs.",
	},
	MigrationClassification::Struct {
		ID: "Mapped_RenamePropagate_Instance_GenericInner",

		Family: TypeFamily::Enum::Entity,

		Category: TypeCategory::Enum::Instance,

		MetaType: MetaType::Enum::Entity,

		Roles: Roles_Entity,

		Capabilities: Capabilities_Entity,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generic inner declaration name replaced by the module-derived semantic name; propagate the rename through producers, consumers, generated projections, tests, fixtures and docs.",
	},
	MigrationClassification::Struct {
		ID: "Reviewed_Unchanged_Domain",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Domain,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "Semantic classification reviewed: Structure family / Domain category; canonical name and path unchanged (no rename required by the Container/Carrier conversion).",
	},
	MigrationClassification::Struct {
		ID: "Mapped_RenamePropagate_Emanation_GenericInner",

		Family: TypeFamily::Enum::Emanation,

		Category: TypeCategory::Enum::Emanation,

		MetaType: MetaType::Enum::Emanation,

		Roles: Roles_Emanation,

		Capabilities: Capabilities_Emanation,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generic inner declaration name replaced by the module-derived semantic name; propagate the rename through producers, consumers, generated projections, tests, fixtures and docs.",
	},
	MigrationClassification::Struct {
		ID: "Reviewed_Unchanged_Placeholder",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Placeholder,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "Semantic classification reviewed: Structure family / Placeholder category; canonical name and path unchanged (no rename required by the Container/Carrier conversion).",
	},
	MigrationClassification::Struct {
		ID: "Generated_RegenerateProjection_Report",

		Family: TypeFamily::Enum::Information,

		Category: TypeCategory::Enum::Report,

		MetaType: MetaType::Enum::Information,

		Roles: Roles_Information,

		Capabilities: Capabilities_Information,

		Compatibility: CompatibilityRequirement::Enum::RegenerateProjection,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generated projection; regenerate from the canonical owner/generator after migrating its schema to Container/Carrier; never hand-edit the projection.",
	},
	MigrationClassification::Struct {
		ID: "Generated_RegenerateProjection_Graph",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Graph,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::RegenerateProjection,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generated projection; regenerate from the canonical owner/generator after migrating its schema to Container/Carrier; never hand-edit the projection.",
	},
	MigrationClassification::Struct {
		ID: "Reviewed_Unchanged_Declaration",

		Family: TypeFamily::Enum::Information,

		Category: TypeCategory::Enum::Declaration,

		MetaType: MetaType::Enum::Information,

		Roles: Roles_Information,

		Capabilities: Capabilities_Information,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "Semantic classification reviewed: Information family / Declaration category; canonical name and path unchanged (no rename required by the Container/Carrier conversion).",
	},
	MigrationClassification::Struct {
		ID: "Reviewed_Unchanged_Context",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Context,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "Semantic classification reviewed: Structure family / Context category; canonical name and path unchanged (no rename required by the Container/Carrier conversion).",
	},
	MigrationClassification::Struct {
		ID: "Test_Reviewed_Scope",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Scope,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "Test-only declaration; behavioral coverage retained and converted to type-system behavior contracts.",
	},
	MigrationClassification::Struct {
		ID: "Test_Reviewed_Message",

		Family: TypeFamily::Enum::Information,

		Category: TypeCategory::Enum::Message,

		MetaType: MetaType::Enum::Information,

		Roles: Roles_Information,

		Capabilities: Capabilities_Information,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "Test-only declaration; behavioral coverage retained and converted to type-system behavior contracts.",
	},
	MigrationClassification::Struct {
		ID: "Mapped_RenamePropagate_Emanation_FullWord",

		Family: TypeFamily::Enum::Emanation,

		Category: TypeCategory::Enum::Emanation,

		MetaType: MetaType::Enum::Emanation,

		Roles: Roles_Emanation,

		Capabilities: Capabilities_Emanation,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Full-word naming normalization; propagate the rename through producers, consumers, generated projections, tests, fixtures and docs.",
	},
	MigrationClassification::Struct {
		ID: "Mapped_RenamePropagate_Domain_FullWord",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Domain,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Full-word naming normalization; propagate the rename through producers, consumers, generated projections, tests, fixtures and docs.",
	},
	MigrationClassification::Struct {
		ID: "Mapped_RenamePropagate_Statement_GenericInner",

		Family: TypeFamily::Enum::Information,

		Category: TypeCategory::Enum::Statement,

		MetaType: MetaType::Enum::Information,

		Roles: Roles_Information,

		Capabilities: Capabilities_Information,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generic inner declaration name replaced by the module-derived semantic name; propagate the rename through producers, consumers, generated projections, tests, fixtures and docs.",
	},
	MigrationClassification::Struct {
		ID: "Mapped_RenamePropagate_Placeholder_GenericInner",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Placeholder,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generic inner declaration name replaced by the module-derived semantic name; propagate the rename through producers, consumers, generated projections, tests, fixtures and docs.",
	},
	MigrationClassification::Struct {
		ID: "Mapped_RenamePropagate_Domain_GenericInner",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Domain,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generic inner declaration name replaced by the module-derived semantic name; propagate the rename through producers, consumers, generated projections, tests, fixtures and docs.",
	},
	MigrationClassification::Struct {
		ID: "Reviewed_Unchanged_Cognitive",

		Family: TypeFamily::Enum::Cognitive,

		Category: TypeCategory::Enum::Cognitive,

		MetaType: MetaType::Enum::Cognitive,

		Roles: Roles_Cognitive,

		Capabilities: Capabilities_Cognitive,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "Semantic classification reviewed: Cognitive family / Cognitive category; canonical name and path unchanged (no rename required by the Container/Carrier conversion).",
	},
	MigrationClassification::Struct {
		ID: "Mapped_RenamePropagate_Repository_GenericInner",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Repository,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generic inner declaration name replaced by the module-derived semantic name; propagate the rename through producers, consumers, generated projections, tests, fixtures and docs.",
	},
	MigrationClassification::Struct {
		ID: "Reviewed_Unchanged_Statement",

		Family: TypeFamily::Enum::Information,

		Category: TypeCategory::Enum::Statement,

		MetaType: MetaType::Enum::Information,

		Roles: Roles_Information,

		Capabilities: Capabilities_Information,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "Semantic classification reviewed: Information family / Statement category; canonical name and path unchanged (no rename required by the Container/Carrier conversion).",
	},
	MigrationClassification::Struct {
		ID: "Reviewed_Unchanged_Repository",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Repository,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "Semantic classification reviewed: Structure family / Repository category; canonical name and path unchanged (no rename required by the Container/Carrier conversion).",
	},
	MigrationClassification::Struct {
		ID: "Test_Reviewed_Schema",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Schema,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "Test-only declaration; behavioral coverage retained and converted to type-system behavior contracts.",
	},
	MigrationClassification::Struct {
		ID: "Test_RenamePropagate_Function_GenericInner",

		Family: TypeFamily::Enum::Function,

		Category: TypeCategory::Enum::Function,

		MetaType: MetaType::Enum::Function,

		Roles: Roles_Function,

		Capabilities: Capabilities_Function,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Test-only declaration rename (GenericInner); update tests and fixtures together.",
	},
	MigrationClassification::Struct {
		ID: "Test_RenamePropagate_Environment_GenericInner",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Environment,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Test-only declaration rename (GenericInner); update tests and fixtures together.",
	},
	MigrationClassification::Struct {
		ID: "Test_RenamePropagate_Property_GenericInner",

		Family: TypeFamily::Enum::Property,

		Category: TypeCategory::Enum::Property,

		MetaType: MetaType::Enum::Property,

		Roles: Roles_Property,

		Capabilities: Capabilities_Property,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Test-only declaration rename (GenericInner); update tests and fixtures together.",
	},
	MigrationClassification::Struct {
		ID: "Test_RenamePropagate_Atom_GenericInner",

		Family: TypeFamily::Enum::Entity,

		Category: TypeCategory::Enum::Atom,

		MetaType: MetaType::Enum::Entity,

		Roles: Roles_Entity,

		Capabilities: Capabilities_Entity,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Test-only declaration rename (GenericInner); update tests and fixtures together.",
	},
	MigrationClassification::Struct {
		ID: "Generated_RenamePropagate_Scope_GenericInner",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Scope,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generated projection rename (GenericInner); update the generator schema and regenerate the projection from the canonical owner.",
	},
	MigrationClassification::Struct {
		ID: "Generated_RenamePropagate_Atom_GenericInner",

		Family: TypeFamily::Enum::Entity,

		Category: TypeCategory::Enum::Atom,

		MetaType: MetaType::Enum::Entity,

		Roles: Roles_Entity,

		Capabilities: Capabilities_Entity,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generated projection rename (GenericInner); update the generator schema and regenerate the projection from the canonical owner.",
	},
	MigrationClassification::Struct {
		ID: "Generated_RenamePropagate_Modality_GenericInner",

		Family: TypeFamily::Enum::Modality,

		Category: TypeCategory::Enum::Modality,

		MetaType: MetaType::Enum::Modality,

		Roles: Roles_Modality,

		Capabilities: Capabilities_Modality,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generated projection rename (GenericInner); update the generator schema and regenerate the projection from the canonical owner.",
	},
	MigrationClassification::Struct {
		ID: "Generated_RenamePropagate_State_GenericInner",

		Family: TypeFamily::Enum::State,

		Category: TypeCategory::Enum::State,

		MetaType: MetaType::Enum::State,

		Roles: Roles_State,

		Capabilities: Capabilities_State,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generated projection rename (GenericInner); update the generator schema and regenerate the projection from the canonical owner.",
	},
	MigrationClassification::Struct {
		ID: "Generated_RenamePropagate_Group_GenericInner",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Group,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generated projection rename (GenericInner); update the generator schema and regenerate the projection from the canonical owner.",
	},
	MigrationClassification::Struct {
		ID: "Generated_RegenerateProjection_Placeholder",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Placeholder,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::RegenerateProjection,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generated projection; regenerate from the canonical owner/generator after migrating its schema to Container/Carrier; never hand-edit the projection.",
	},
	MigrationClassification::Struct {
		ID: "Test_Reviewed_Relation",

		Family: TypeFamily::Enum::Relation,

		Category: TypeCategory::Enum::Relation,

		MetaType: MetaType::Enum::Relation,

		Roles: Roles_Relation,

		Capabilities: Capabilities_Relation,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "Test-only declaration; behavioral coverage retained and converted to type-system behavior contracts.",
	},
	MigrationClassification::Struct {
		ID: "Reviewed_Unchanged_Partition",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Partition,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "Semantic classification reviewed: Structure family / Partition category; canonical name and path unchanged (no rename required by the Container/Carrier conversion).",
	},
	MigrationClassification::Struct {
		ID: "Test_Reviewed_Signal",

		Family: TypeFamily::Enum::Information,

		Category: TypeCategory::Enum::Signal,

		MetaType: MetaType::Enum::Information,

		Roles: Roles_Information,

		Capabilities: Capabilities_Information,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "Test-only declaration; behavioral coverage retained and converted to type-system behavior contracts.",
	},
	MigrationClassification::Struct {
		ID: "Generated_RenamePropagate_Container_GenericInner",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Container,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Container,

		Capabilities: Capabilities_Container,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generated projection rename (GenericInner); update the generator schema and regenerate the projection from the canonical owner.",
	},
	MigrationClassification::Struct {
		ID: "Generated_RenamePropagate_Environment_GenericInner",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Environment,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generated projection rename (GenericInner); update the generator schema and regenerate the projection from the canonical owner.",
	},
	MigrationClassification::Struct {
		ID: "Mapped_RenamePropagate_Property_FullWord",

		Family: TypeFamily::Enum::Property,

		Category: TypeCategory::Enum::Property,

		MetaType: MetaType::Enum::Property,

		Roles: Roles_Property,

		Capabilities: Capabilities_Property,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Full-word naming normalization; propagate the rename through producers, consumers, generated projections, tests, fixtures and docs.",
	},
	MigrationClassification::Struct {
		ID: "Mapped_RenamePropagate_Process_FullWord",

		Family: TypeFamily::Enum::Process,

		Category: TypeCategory::Enum::Process,

		MetaType: MetaType::Enum::Process,

		Roles: Roles_Process,

		Capabilities: Capabilities_Process,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Full-word naming normalization; propagate the rename through producers, consumers, generated projections, tests, fixtures and docs.",
	},
	MigrationClassification::Struct {
		ID: "Test_Reviewed_Collection",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Collection,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "Test-only declaration; behavioral coverage retained and converted to type-system behavior contracts.",
	},
	MigrationClassification::Struct {
		ID: "Mapped_RenamePropagate_Function_FullWord",

		Family: TypeFamily::Enum::Function,

		Category: TypeCategory::Enum::Function,

		MetaType: MetaType::Enum::Function,

		Roles: Roles_Function,

		Capabilities: Capabilities_Function,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Full-word naming normalization; propagate the rename through producers, consumers, generated projections, tests, fixtures and docs.",
	},
	MigrationClassification::Struct {
		ID: "Generated_RenamePropagate_Function_GenericInner",

		Family: TypeFamily::Enum::Function,

		Category: TypeCategory::Enum::Function,

		MetaType: MetaType::Enum::Function,

		Roles: Roles_Function,

		Capabilities: Capabilities_Function,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generated projection rename (GenericInner); update the generator schema and regenerate the projection from the canonical owner.",
	},
	MigrationClassification::Struct {
		ID: "Generated_RenamePropagate_Report_GenericInner",

		Family: TypeFamily::Enum::Information,

		Category: TypeCategory::Enum::Report,

		MetaType: MetaType::Enum::Information,

		Roles: Roles_Information,

		Capabilities: Capabilities_Information,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generated projection rename (GenericInner); update the generator schema and regenerate the projection from the canonical owner.",
	},
	MigrationClassification::Struct {
		ID: "Generated_RenamePropagate_Emanation_GenericInner",

		Family: TypeFamily::Enum::Emanation,

		Category: TypeCategory::Enum::Emanation,

		MetaType: MetaType::Enum::Emanation,

		Roles: Roles_Emanation,

		Capabilities: Capabilities_Emanation,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generated projection rename (GenericInner); update the generator schema and regenerate the projection from the canonical owner.",
	},
	MigrationClassification::Struct {
		ID: "Test_RenamePropagate_Constraint_GenericInner",

		Family: TypeFamily::Enum::Constraint,

		Category: TypeCategory::Enum::Constraint,

		MetaType: MetaType::Enum::Constraint,

		Roles: Roles_Constraint,

		Capabilities: Capabilities_Constraint,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Test-only declaration rename (GenericInner); update tests and fixtures together.",
	},
	MigrationClassification::Struct {
		ID: "Mapped_RenamePropagate_Transformation_GenericInner",

		Family: TypeFamily::Enum::Transformation,

		Category: TypeCategory::Enum::Transformation,

		MetaType: MetaType::Enum::Transformation,

		Roles: Roles_Transformation,

		Capabilities: Capabilities_Transformation,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generic inner declaration name replaced by the module-derived semantic name; propagate the rename through producers, consumers, generated projections, tests, fixtures and docs.",
	},
	MigrationClassification::Struct {
		ID: "Mapped_RenamePropagate_Modality_Acronym",

		Family: TypeFamily::Enum::Modality,

		Category: TypeCategory::Enum::Modality,

		MetaType: MetaType::Enum::Modality,

		Roles: Roles_Modality,

		Capabilities: Capabilities_Modality,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Canonical acronym casing normalization; propagate the rename through producers, consumers, generated projections, tests, fixtures and docs.",
	},
	MigrationClassification::Struct {
		ID: "Test_Reviewed_Process",

		Family: TypeFamily::Enum::Process,

		Category: TypeCategory::Enum::Process,

		MetaType: MetaType::Enum::Process,

		Roles: Roles_Process,

		Capabilities: Capabilities_Process,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "Test-only declaration; behavioral coverage retained and converted to type-system behavior contracts.",
	},
	MigrationClassification::Struct {
		ID: "Test_Reviewed_Group",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Group,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "Test-only declaration; behavioral coverage retained and converted to type-system behavior contracts.",
	},
	MigrationClassification::Struct {
		ID: "Test_Reviewed_State",

		Family: TypeFamily::Enum::State,

		Category: TypeCategory::Enum::State,

		MetaType: MetaType::Enum::State,

		Roles: Roles_State,

		Capabilities: Capabilities_State,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "Test-only declaration; behavioral coverage retained and converted to type-system behavior contracts.",
	},
	MigrationClassification::Struct {
		ID: "External_Reviewed_Container",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Container,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Container,

		Capabilities: Capabilities_Container,

		Compatibility: CompatibilityRequirement::Enum::PreserveExternal,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "External/upstream name preserved verbatim; not renamed.",
	},
	MigrationClassification::Struct {
		ID: "Generated_RegenerateProjection_Collection",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Collection,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::RegenerateProjection,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generated projection; regenerate from the canonical owner/generator after migrating its schema to Container/Carrier; never hand-edit the projection.",
	},
	MigrationClassification::Struct {
		ID: "Test_RenamePropagate_Function_FullWord",

		Family: TypeFamily::Enum::Function,

		Category: TypeCategory::Enum::Function,

		MetaType: MetaType::Enum::Function,

		Roles: Roles_Function,

		Capabilities: Capabilities_Function,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Test-only declaration rename (FullWord); update tests and fixtures together.",
	},
	MigrationClassification::Struct {
		ID: "Generated_RegenerateProjection_Signal",

		Family: TypeFamily::Enum::Information,

		Category: TypeCategory::Enum::Signal,

		MetaType: MetaType::Enum::Information,

		Roles: Roles_Information,

		Capabilities: Capabilities_Information,

		Compatibility: CompatibilityRequirement::Enum::RegenerateProjection,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generated projection; regenerate from the canonical owner/generator after migrating its schema to Container/Carrier; never hand-edit the projection.",
	},
	MigrationClassification::Struct {
		ID: "Generated_RegenerateProjection_Emanation",

		Family: TypeFamily::Enum::Emanation,

		Category: TypeCategory::Enum::Emanation,

		MetaType: MetaType::Enum::Emanation,

		Roles: Roles_Emanation,

		Capabilities: Capabilities_Emanation,

		Compatibility: CompatibilityRequirement::Enum::RegenerateProjection,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generated projection; regenerate from the canonical owner/generator after migrating its schema to Container/Carrier; never hand-edit the projection.",
	},
	MigrationClassification::Struct {
		ID: "Generated_RegenerateProjection_Notification",

		Family: TypeFamily::Enum::Information,

		Category: TypeCategory::Enum::Notification,

		MetaType: MetaType::Enum::Information,

		Roles: Roles_Information,

		Capabilities: Capabilities_Information,

		Compatibility: CompatibilityRequirement::Enum::RegenerateProjection,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generated projection; regenerate from the canonical owner/generator after migrating its schema to Container/Carrier; never hand-edit the projection.",
	},
	MigrationClassification::Struct {
		ID: "Test_Reviewed_Placeholder",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Placeholder,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "Test-only declaration; behavioral coverage retained and converted to type-system behavior contracts.",
	},
	MigrationClassification::Struct {
		ID: "Test_RenamePropagate_Modality_GenericInner",

		Family: TypeFamily::Enum::Modality,

		Category: TypeCategory::Enum::Modality,

		MetaType: MetaType::Enum::Modality,

		Roles: Roles_Modality,

		Capabilities: Capabilities_Modality,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Test-only declaration rename (GenericInner); update tests and fixtures together.",
	},
	MigrationClassification::Struct {
		ID: "Test_Reviewed_Registry",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Registry,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "Test-only declaration; behavioral coverage retained and converted to type-system behavior contracts.",
	},
	MigrationClassification::Struct {
		ID: "Generated_RenamePropagate_Atom_Acronym",

		Family: TypeFamily::Enum::Entity,

		Category: TypeCategory::Enum::Atom,

		MetaType: MetaType::Enum::Entity,

		Roles: Roles_Entity,

		Capabilities: Capabilities_Entity,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Generated projection rename (Acronym); update the generator schema and regenerate the projection from the canonical owner.",
	},
	MigrationClassification::Struct {
		ID: "Mapped_RenamePropagate_Atom_FullWord",

		Family: TypeFamily::Enum::Entity,

		Category: TypeCategory::Enum::Atom,

		MetaType: MetaType::Enum::Entity,

		Roles: Roles_Entity,

		Capabilities: Capabilities_Entity,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Full-word naming normalization; propagate the rename through producers, consumers, generated projections, tests, fixtures and docs.",
	},
	MigrationClassification::Struct {
		ID: "CoreCarrier_Collection",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Collection,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Canonical Container/Carrier/Ontology owner type; classified in place as canonical; canonical name unchanged.",
	},
	MigrationClassification::Struct {
		ID: "CoreCarrier_Graph",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Graph,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Canonical Container/Carrier/Ontology owner type; classified in place as canonical; canonical name unchanged.",
	},
	MigrationClassification::Struct {
		ID: "CoreCarrier_Universal",

		Family: TypeFamily::Enum::Entity,

		Category: TypeCategory::Enum::Universal,

		MetaType: MetaType::Enum::Entity,

		Roles: Roles_Entity,

		Capabilities: Capabilities_Entity,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Canonical Container/Carrier/Ontology owner type; classified in place as canonical; canonical name unchanged.",
	},
	MigrationClassification::Struct {
		ID: "CoreCarrier_Container",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Container,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Container,

		Capabilities: Capabilities_Container,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Canonical Container/Carrier/Ontology owner type; classified in place as canonical; canonical name unchanged.",
	},
	MigrationClassification::Struct {
		ID: "CoreMeasure_Atom",

		Family: TypeFamily::Enum::Entity,

		Category: TypeCategory::Enum::Atom,

		MetaType: MetaType::Enum::Entity,

		Roles: Roles_Entity,

		Capabilities: Capabilities_Entity,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Container single-unit measurement value algebra: 1 Container = 1 C; ContainerCount/Weight/Ratio/Measure/Dimension typed quantities.",
	},
	MigrationClassification::Struct {
		ID: "CoreMeasure_Schema",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Schema,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Container single-unit measurement value algebra: 1 Container = 1 C; ContainerCount/Weight/Ratio/Measure/Dimension typed quantities.",
	},
	MigrationClassification::Struct {
		ID: "CoreMeasure_Container",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Container,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Container,

		Capabilities: Capabilities_Container,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Container single-unit measurement value algebra: 1 Container = 1 C; ContainerCount/Weight/Ratio/Measure/Dimension typed quantities.",
	},
	MigrationClassification::Struct {
		ID: "CoreMeasure_Collection",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Collection,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Container single-unit measurement value algebra: 1 Container = 1 C; ContainerCount/Weight/Ratio/Measure/Dimension typed quantities.",
	},
	MigrationClassification::Struct {
		ID: "CoreOntology_Field",

		Family: TypeFamily::Enum::Property,

		Category: TypeCategory::Enum::Field,

		MetaType: MetaType::Enum::Property,

		Roles: Roles_Property,

		Capabilities: Capabilities_Property,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Canonical Type Ontology metadata layer inside Container/Carrier: TypeDescriptor/TypeRegistry/TypeGraph/TypeSchema/TypeInstance/TypeRelation/TypeField/TypeLink/TypeFamily/TypeCategory/MetaType/TypeRole/Capability/UniversalType are Container/Link/closed-enum views, not a parallel architecture.",
	},
	MigrationClassification::Struct {
		ID: "CoreOntologyAlias_Field",

		Family: TypeFamily::Enum::Property,

		Category: TypeCategory::Enum::Field,

		MetaType: MetaType::Enum::Property,

		Roles: Roles_Property,

		Capabilities: Capabilities_Property,

		Compatibility: CompatibilityRequirement::Enum::CanonicalAlias,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Canonical alias of an Ontology type (FieldDescriptor = TypeField, TypeEdge = TypeLink, TypeInstanceID = TypeID, TypeSchemaRow = SchemaFields).",
	},
	MigrationClassification::Struct {
		ID: "CoreOntology_Slot",

		Family: TypeFamily::Enum::Property,

		Category: TypeCategory::Enum::Slot,

		MetaType: MetaType::Enum::Property,

		Roles: Roles_Property,

		Capabilities: Capabilities_Property,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Canonical Type Ontology metadata layer inside Container/Carrier: TypeDescriptor/TypeRegistry/TypeGraph/TypeSchema/TypeInstance/TypeRelation/TypeField/TypeLink/TypeFamily/TypeCategory/MetaType/TypeRole/Capability/UniversalType are Container/Link/closed-enum views, not a parallel architecture.",
	},
	MigrationClassification::Struct {
		ID: "CoreOntology_Schema",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Schema,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Canonical Type Ontology metadata layer inside Container/Carrier: TypeDescriptor/TypeRegistry/TypeGraph/TypeSchema/TypeInstance/TypeRelation/TypeField/TypeLink/TypeFamily/TypeCategory/MetaType/TypeRole/Capability/UniversalType are Container/Link/closed-enum views, not a parallel architecture.",
	},
	MigrationClassification::Struct {
		ID: "CoreOntology_Container",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Container,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Container,

		Capabilities: Capabilities_Container,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Canonical Type Ontology metadata layer inside Container/Carrier: TypeDescriptor/TypeRegistry/TypeGraph/TypeSchema/TypeInstance/TypeRelation/TypeField/TypeLink/TypeFamily/TypeCategory/MetaType/TypeRole/Capability/UniversalType are Container/Link/closed-enum views, not a parallel architecture.",
	},
	MigrationClassification::Struct {
		ID: "CoreOntology_Semantic",

		Family: TypeFamily::Enum::Semantic,

		Category: TypeCategory::Enum::Semantic,

		MetaType: MetaType::Enum::Semantic,

		Roles: Roles_Semantic,

		Capabilities: Capabilities_Semantic,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Canonical Type Ontology metadata layer inside Container/Carrier: TypeDescriptor/TypeRegistry/TypeGraph/TypeSchema/TypeInstance/TypeRelation/TypeField/TypeLink/TypeFamily/TypeCategory/MetaType/TypeRole/Capability/UniversalType are Container/Link/closed-enum views, not a parallel architecture.",
	},
	MigrationClassification::Struct {
		ID: "CoreOntology_Instance",

		Family: TypeFamily::Enum::Entity,

		Category: TypeCategory::Enum::Instance,

		MetaType: MetaType::Enum::Entity,

		Roles: Roles_Entity,

		Capabilities: Capabilities_Entity,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Canonical Type Ontology metadata layer inside Container/Carrier: TypeDescriptor/TypeRegistry/TypeGraph/TypeSchema/TypeInstance/TypeRelation/TypeField/TypeLink/TypeFamily/TypeCategory/MetaType/TypeRole/Capability/UniversalType are Container/Link/closed-enum views, not a parallel architecture.",
	},
	MigrationClassification::Struct {
		ID: "CoreOntologyAlias_Semantic",

		Family: TypeFamily::Enum::Semantic,

		Category: TypeCategory::Enum::Semantic,

		MetaType: MetaType::Enum::Semantic,

		Roles: Roles_Semantic,

		Capabilities: Capabilities_Semantic,

		Compatibility: CompatibilityRequirement::Enum::CanonicalAlias,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Canonical alias of an Ontology type (FieldDescriptor = TypeField, TypeEdge = TypeLink, TypeInstanceID = TypeID, TypeSchemaRow = SchemaFields).",
	},
	MigrationClassification::Struct {
		ID: "CoreOntology_Registry",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Registry,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Canonical Type Ontology metadata layer inside Container/Carrier: TypeDescriptor/TypeRegistry/TypeGraph/TypeSchema/TypeInstance/TypeRelation/TypeField/TypeLink/TypeFamily/TypeCategory/MetaType/TypeRole/Capability/UniversalType are Container/Link/closed-enum views, not a parallel architecture.",
	},
	MigrationClassification::Struct {
		ID: "CoreOntology_Graph",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Graph,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Canonical Type Ontology metadata layer inside Container/Carrier: TypeDescriptor/TypeRegistry/TypeGraph/TypeSchema/TypeInstance/TypeRelation/TypeField/TypeLink/TypeFamily/TypeCategory/MetaType/TypeRole/Capability/UniversalType are Container/Link/closed-enum views, not a parallel architecture.",
	},
	MigrationClassification::Struct {
		ID: "CoreOntology_Link",

		Family: TypeFamily::Enum::Relation,

		Category: TypeCategory::Enum::Link,

		MetaType: MetaType::Enum::Relation,

		Roles: Roles_Relation,

		Capabilities: Capabilities_Relation,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Canonical Type Ontology metadata layer inside Container/Carrier: TypeDescriptor/TypeRegistry/TypeGraph/TypeSchema/TypeInstance/TypeRelation/TypeField/TypeLink/TypeFamily/TypeCategory/MetaType/TypeRole/Capability/UniversalType are Container/Link/closed-enum views, not a parallel architecture.",
	},
	MigrationClassification::Struct {
		ID: "CoreOntologyAlias_Link",

		Family: TypeFamily::Enum::Relation,

		Category: TypeCategory::Enum::Link,

		MetaType: MetaType::Enum::Relation,

		Roles: Roles_Relation,

		Capabilities: Capabilities_Relation,

		Compatibility: CompatibilityRequirement::Enum::CanonicalAlias,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Canonical alias of an Ontology type (FieldDescriptor = TypeField, TypeEdge = TypeLink, TypeInstanceID = TypeID, TypeSchemaRow = SchemaFields).",
	},
	MigrationClassification::Struct {
		ID: "CoreOntologyAlias_Container",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Container,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Container,

		Capabilities: Capabilities_Container,

		Compatibility: CompatibilityRequirement::Enum::CanonicalAlias,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Canonical alias of an Ontology type (FieldDescriptor = TypeField, TypeEdge = TypeLink, TypeInstanceID = TypeID, TypeSchemaRow = SchemaFields).",
	},
	MigrationClassification::Struct {
		ID: "CoreOntology_Universal",

		Family: TypeFamily::Enum::Entity,

		Category: TypeCategory::Enum::Universal,

		MetaType: MetaType::Enum::Entity,

		Roles: Roles_Entity,

		Capabilities: Capabilities_Entity,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Canonical Type Ontology metadata layer inside Container/Carrier: TypeDescriptor/TypeRegistry/TypeGraph/TypeSchema/TypeInstance/TypeRelation/TypeField/TypeLink/TypeFamily/TypeCategory/MetaType/TypeRole/Capability/UniversalType are Container/Link/closed-enum views, not a parallel architecture.",
	},
	MigrationClassification::Struct {
		ID: "Test_Reviewed_Emanation",

		Family: TypeFamily::Enum::Emanation,

		Category: TypeCategory::Enum::Emanation,

		MetaType: MetaType::Enum::Emanation,

		Roles: Roles_Emanation,

		Capabilities: Capabilities_Emanation,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "Test-only declaration; behavioral coverage retained and converted to type-system behavior contracts.",
	},
	MigrationClassification::Struct {
		ID: "Test_Reviewed_Domain",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Domain,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "Test-only declaration; behavioral coverage retained and converted to type-system behavior contracts.",
	},
	MigrationClassification::Struct {
		ID: "Test_Reviewed_Transformation",

		Family: TypeFamily::Enum::Transformation,

		Category: TypeCategory::Enum::Transformation,

		MetaType: MetaType::Enum::Transformation,

		Roles: Roles_Transformation,

		Capabilities: Capabilities_Transformation,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "Test-only declaration; behavioral coverage retained and converted to type-system behavior contracts.",
	},
	MigrationClassification::Struct {
		ID: "Reviewed_Unchanged_Aggregate",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Aggregate,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "Semantic classification reviewed: Structure family / Aggregate category; canonical name and path unchanged (no rename required by the Container/Carrier conversion).",
	},
	MigrationClassification::Struct {
		ID: "Test_Reviewed_Severance",

		Family: TypeFamily::Enum::Severance,

		Category: TypeCategory::Enum::Severance,

		MetaType: MetaType::Enum::Severance,

		Roles: Roles_Severance,

		Capabilities: Capabilities_Severance,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "Test-only declaration; behavioral coverage retained and converted to type-system behavior contracts.",
	},
	MigrationClassification::Struct {
		ID: "CoreNoticeDomain_Container",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Container,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Container,

		Capabilities: Capabilities_Container,

		Compatibility: CompatibilityRequirement::Enum::CanonicalAlias,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Domain alias over Notice<Subject> (Effect/Provider/State/Command/WebviewMessage/ExternalProtocol/Derivation/Local/Process/Composition/Knowledge/Buffer/Catalog/Graph); thin domain alias of the canonical Container row; no parallel root.",
	},
	MigrationClassification::Struct {
		ID: "CoreCarrier_Entity",

		Family: TypeFamily::Enum::Entity,

		Category: TypeCategory::Enum::Entity,

		MetaType: MetaType::Enum::Entity,

		Roles: Roles_Entity,

		Capabilities: Capabilities_Entity,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Canonical Container/Carrier/Ontology owner type; classified in place as canonical; canonical name unchanged.",
	},
	MigrationClassification::Struct {
		ID: "NoticeDomainRemoved",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Container,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Container,

		Capabilities: Capabilities_Container,

		Compatibility: CompatibilityRequirement::Enum::DeleteSuperseded,

		Status: MigrationStatus::Enum::Removed,

		Rationale: "Duplicate Surface-shaped domain subject/alias folded into SurfaceKind + FunctionalityFamily; delete superseded Common::Notice domain alias (no parallel root).",
	},
	MigrationClassification::Struct {
		ID: "Reviewed_Unchanged_Upstream_Container",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Container,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Container,

		Capabilities: Capabilities_Container,

		Compatibility: CompatibilityRequirement::Enum::PreserveExternal,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "Upstream VS Code declaration mirrored verbatim (Rest Declare / generated projection); upstream names preserved verbatim per naming standard; not renamed.",
	},
	MigrationClassification::Struct {
		ID: "Reviewed_Unchanged_Upstream_Atom",

		Family: TypeFamily::Enum::Entity,

		Category: TypeCategory::Enum::Atom,

		MetaType: MetaType::Enum::Entity,

		Roles: Roles_Entity,

		Capabilities: Capabilities_Entity,

		Compatibility: CompatibilityRequirement::Enum::PreserveExternal,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "Upstream VS Code declaration mirrored verbatim (Rest Declare / generated projection); upstream names preserved verbatim per naming standard; not renamed.",
	},
	MigrationClassification::Struct {
		ID: "Migrated_RenamePropagate_Semantic_Acronym",

		Family: TypeFamily::Enum::Semantic,

		Category: TypeCategory::Enum::Semantic,

		MetaType: MetaType::Enum::Semantic,

		Roles: Roles_Semantic,

		Capabilities: Capabilities_Semantic,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Canonical nomenclature normalization (Acronym) applied and propagated by task-63/task-136; old-name record retained for traceability; canonical names enforced by the migration validation gate.",
	},
	MigrationClassification::Struct {
		ID: "Migrated_RenamePropagate_Modality_Acronym",

		Family: TypeFamily::Enum::Modality,

		Category: TypeCategory::Enum::Modality,

		MetaType: MetaType::Enum::Modality,

		Roles: Roles_Modality,

		Capabilities: Capabilities_Modality,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Canonical nomenclature normalization (Acronym) applied and propagated by task-63/task-136; old-name record retained for traceability; canonical names enforced by the migration validation gate.",
	},
	MigrationClassification::Struct {
		ID: "Migrated_RenamePropagate_Function_Acronym",

		Family: TypeFamily::Enum::Function,

		Category: TypeCategory::Enum::Function,

		MetaType: MetaType::Enum::Function,

		Roles: Roles_Function,

		Capabilities: Capabilities_Function,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Canonical nomenclature normalization (Acronym) applied and propagated by task-63/task-136; old-name record retained for traceability; canonical names enforced by the migration validation gate.",
	},
	MigrationClassification::Struct {
		ID: "Migrated_RenamePropagate_Function_FullWord",

		Family: TypeFamily::Enum::Function,

		Category: TypeCategory::Enum::Function,

		MetaType: MetaType::Enum::Function,

		Roles: Roles_Function,

		Capabilities: Capabilities_Function,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Canonical nomenclature normalization (FullWord) applied and propagated by task-63/task-136; old-name record retained for traceability; canonical names enforced by the migration validation gate.",
	},
	MigrationClassification::Struct {
		ID: "Migrated_RenamePropagate_Container_FullWord",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Container,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Container,

		Capabilities: Capabilities_Container,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Canonical nomenclature normalization (FullWord) applied and propagated by task-63/task-136; old-name record retained for traceability; canonical names enforced by the migration validation gate.",
	},
	MigrationClassification::Struct {
		ID: "Migrated_RenamePropagate_Emanation_FullWord",

		Family: TypeFamily::Enum::Emanation,

		Category: TypeCategory::Enum::Emanation,

		MetaType: MetaType::Enum::Emanation,

		Roles: Roles_Emanation,

		Capabilities: Capabilities_Emanation,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Canonical nomenclature normalization (FullWord) applied and propagated by task-63/task-136; old-name record retained for traceability; canonical names enforced by the migration validation gate.",
	},
	MigrationClassification::Struct {
		ID: "Migrated_RenamePropagate_Process_FullWord",

		Family: TypeFamily::Enum::Process,

		Category: TypeCategory::Enum::Process,

		MetaType: MetaType::Enum::Process,

		Roles: Roles_Process,

		Capabilities: Capabilities_Process,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Canonical nomenclature normalization (FullWord) applied and propagated by task-63/task-136; old-name record retained for traceability; canonical names enforced by the migration validation gate.",
	},
	MigrationClassification::Struct {
		ID: "Migrated_RenamePropagate_Domain_FullWord",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Domain,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Canonical nomenclature normalization (FullWord) applied and propagated by task-63/task-136; old-name record retained for traceability; canonical names enforced by the migration validation gate.",
	},
	MigrationClassification::Struct {
		ID: "Migrated_RenamePropagate_Property_FullWord",

		Family: TypeFamily::Enum::Property,

		Category: TypeCategory::Enum::Property,

		MetaType: MetaType::Enum::Property,

		Roles: Roles_Property,

		Capabilities: Capabilities_Property,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Canonical nomenclature normalization (FullWord) applied and propagated by task-63/task-136; old-name record retained for traceability; canonical names enforced by the migration validation gate.",
	},
	MigrationClassification::Struct {
		ID: "Migrated_RenamePropagate_Message_FullWord",

		Family: TypeFamily::Enum::Information,

		Category: TypeCategory::Enum::Message,

		MetaType: MetaType::Enum::Information,

		Roles: Roles_Information,

		Capabilities: Capabilities_Information,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Canonical nomenclature normalization (FullWord) applied and propagated by task-63/task-136; old-name record retained for traceability; canonical names enforced by the migration validation gate.",
	},
	MigrationClassification::Struct {
		ID: "Migrated_RenamePropagate_Atom_FullWord",

		Family: TypeFamily::Enum::Entity,

		Category: TypeCategory::Enum::Atom,

		MetaType: MetaType::Enum::Entity,

		Roles: Roles_Entity,

		Capabilities: Capabilities_Entity,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Canonical nomenclature normalization (FullWord) applied and propagated by task-63/task-136; old-name record retained for traceability; canonical names enforced by the migration validation gate.",
	},
	MigrationClassification::Struct {
		ID: "Mapped_CanonicalAlias_Container",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Container,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Container,

		Capabilities: Capabilities_Container,

		Compatibility: CompatibilityRequirement::Enum::CanonicalAlias,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Renamed/deleted Substrate row is now a canonical alias of the Evidential canonical record row; propagate alias consumers; old-name record retained for traceability.",
	},
	MigrationClassification::Struct {
		ID: "Mapped_CanonicalAlias_Schema",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Schema,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::CanonicalAlias,

		Status: MigrationStatus::Enum::Mapped,

		Rationale: "Substrate Kind alias now resolves to the Evidential canonical RecordKind marker; old-name record retained for traceability.",
	},
	MigrationClassification::Struct {
		ID: "Removed_CarrierBody",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Container,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Container,

		Capabilities: Capabilities_Container,

		Compatibility: CompatibilityRequirement::Enum::DeleteSuperseded,

		Status: MigrationStatus::Enum::Removed,

		Rationale: "Substrate carrier body row deleted; canonical replacement is the owning Substrate canonical row (Evidential Record row / Syntactic Summary row); old-name record retained for traceability.",
	},
	MigrationClassification::Struct {
		ID: "Reviewed_MacroGenerated_Modality",

		Family: TypeFamily::Enum::Modality,

		Category: TypeCategory::Enum::Modality,

		MetaType: MetaType::Enum::Modality,

		Roles: Roles_Modality,

		Capabilities: Capabilities_Modality,

		Compatibility: CompatibilityRequirement::Enum::Unchanged,

		Status: MigrationStatus::Enum::Reviewed,

		Rationale: "Inner Enum generated by Carrier::Define_Closed_Module!/Define_Closed_Enum! closed-module macro; canonical inner-name contract is Enum inside the closed module (taxonomy name carried by module path); macro-generated, not renamed.",
	},
	MigrationClassification::Struct {
		ID: "Migrated_RenamePropagate_Registry_GenericInner",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Registry,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Generic inner declaration renamed to the module-derived semantic canonical name and propagated by task-223..228; old-name record retained for traceability; canonical names enforced by the migration validation gate.",
	},
	MigrationClassification::Struct {
		ID: "Migrated_RenamePropagate_Container_GenericInner",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Container,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Container,

		Capabilities: Capabilities_Container,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Generic inner declaration renamed to the module-derived semantic canonical name and propagated by task-223..228; old-name record retained for traceability; canonical names enforced by the migration validation gate.",
	},
	MigrationClassification::Struct {
		ID: "Migrated_RenamePropagate_State_GenericInner",

		Family: TypeFamily::Enum::State,

		Category: TypeCategory::Enum::State,

		MetaType: MetaType::Enum::State,

		Roles: Roles_State,

		Capabilities: Capabilities_State,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Generic inner declaration renamed to the module-derived semantic canonical name and propagated by task-223..228; old-name record retained for traceability; canonical names enforced by the migration validation gate.",
	},
	MigrationClassification::Struct {
		ID: "Migrated_RenamePropagate_Atom_GenericInner",

		Family: TypeFamily::Enum::Entity,

		Category: TypeCategory::Enum::Atom,

		MetaType: MetaType::Enum::Entity,

		Roles: Roles_Entity,

		Capabilities: Capabilities_Entity,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Generic inner declaration renamed to the module-derived semantic canonical name and propagated by task-223..228; old-name record retained for traceability; canonical names enforced by the migration validation gate.",
	},
	MigrationClassification::Struct {
		ID: "Migrated_RenamePropagate_Channel_GenericInner",

		Family: TypeFamily::Enum::Process,

		Category: TypeCategory::Enum::Channel,

		MetaType: MetaType::Enum::Process,

		Roles: Roles_Channel,

		Capabilities: Capabilities_Channel,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Generic inner declaration renamed to the module-derived semantic canonical name and propagated by task-223..228; old-name record retained for traceability; canonical names enforced by the migration validation gate.",
	},
	MigrationClassification::Struct {
		ID: "Migrated_RenamePropagate_Modality_GenericInner",

		Family: TypeFamily::Enum::Modality,

		Category: TypeCategory::Enum::Modality,

		MetaType: MetaType::Enum::Modality,

		Roles: Roles_Modality,

		Capabilities: Capabilities_Modality,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Generic inner declaration renamed to the module-derived semantic canonical name and propagated by task-223..228; old-name record retained for traceability; canonical names enforced by the migration validation gate.",
	},
	MigrationClassification::Struct {
		ID: "Migrated_RenamePropagate_Graph_GenericInner",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Graph,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Generic inner declaration renamed to the module-derived semantic canonical name and propagated by task-223..228; old-name record retained for traceability; canonical names enforced by the migration validation gate.",
	},
	MigrationClassification::Struct {
		ID: "Migrated_RenamePropagate_Report_GenericInner",

		Family: TypeFamily::Enum::Information,

		Category: TypeCategory::Enum::Report,

		MetaType: MetaType::Enum::Information,

		Roles: Roles_Information,

		Capabilities: Capabilities_Information,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Generic inner declaration renamed to the module-derived semantic canonical name and propagated by task-223..228; old-name record retained for traceability; canonical names enforced by the migration validation gate.",
	},
	MigrationClassification::Struct {
		ID: "Migrated_RenamePropagate_Semantic_GenericInner",

		Family: TypeFamily::Enum::Semantic,

		Category: TypeCategory::Enum::Semantic,

		MetaType: MetaType::Enum::Semantic,

		Roles: Roles_Semantic,

		Capabilities: Capabilities_Semantic,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Generic inner declaration renamed to the module-derived semantic canonical name and propagated by task-223..228; old-name record retained for traceability; canonical names enforced by the migration validation gate.",
	},
	MigrationClassification::Struct {
		ID: "Migrated_RenamePropagate_Relation_GenericInner",

		Family: TypeFamily::Enum::Relation,

		Category: TypeCategory::Enum::Relation,

		MetaType: MetaType::Enum::Relation,

		Roles: Roles_Relation,

		Capabilities: Capabilities_Relation,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Generic inner declaration renamed to the module-derived semantic canonical name and propagated by task-223..228; old-name record retained for traceability; canonical names enforced by the migration validation gate.",
	},
	MigrationClassification::Struct {
		ID: "Migrated_RenamePropagate_Function_GenericInner",

		Family: TypeFamily::Enum::Function,

		Category: TypeCategory::Enum::Function,

		MetaType: MetaType::Enum::Function,

		Roles: Roles_Function,

		Capabilities: Capabilities_Function,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Generic inner declaration renamed to the module-derived semantic canonical name and propagated by task-223..228; old-name record retained for traceability; canonical names enforced by the migration validation gate.",
	},
	MigrationClassification::Struct {
		ID: "Migrated_RenamePropagate_Context_GenericInner",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Context,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Generic inner declaration renamed to the module-derived semantic canonical name and propagated by task-223..228; old-name record retained for traceability; canonical names enforced by the migration validation gate.",
	},
	MigrationClassification::Struct {
		ID: "Migrated_RenamePropagate_Signal_GenericInner",

		Family: TypeFamily::Enum::Information,

		Category: TypeCategory::Enum::Signal,

		MetaType: MetaType::Enum::Information,

		Roles: Roles_Information,

		Capabilities: Capabilities_Information,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Generic inner declaration renamed to the module-derived semantic canonical name and propagated by task-223..228; old-name record retained for traceability; canonical names enforced by the migration validation gate.",
	},
	MigrationClassification::Struct {
		ID: "Migrated_RenamePropagate_Message_GenericInner",

		Family: TypeFamily::Enum::Information,

		Category: TypeCategory::Enum::Message,

		MetaType: MetaType::Enum::Information,

		Roles: Roles_Information,

		Capabilities: Capabilities_Information,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Generic inner declaration renamed to the module-derived semantic canonical name and propagated by task-223..228; old-name record retained for traceability; canonical names enforced by the migration validation gate.",
	},
	MigrationClassification::Struct {
		ID: "Migrated_RenamePropagate_Constraint_GenericInner",

		Family: TypeFamily::Enum::Constraint,

		Category: TypeCategory::Enum::Constraint,

		MetaType: MetaType::Enum::Constraint,

		Roles: Roles_Constraint,

		Capabilities: Capabilities_Constraint,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Generic inner declaration renamed to the module-derived semantic canonical name and propagated by task-223..228; old-name record retained for traceability; canonical names enforced by the migration validation gate.",
	},
	MigrationClassification::Struct {
		ID: "Migrated_RenamePropagate_Process_GenericInner",

		Family: TypeFamily::Enum::Process,

		Category: TypeCategory::Enum::Process,

		MetaType: MetaType::Enum::Process,

		Roles: Roles_Process,

		Capabilities: Capabilities_Process,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Generic inner declaration renamed to the module-derived semantic canonical name and propagated by task-223..228; old-name record retained for traceability; canonical names enforced by the migration validation gate.",
	},
	MigrationClassification::Struct {
		ID: "Migrated_RenamePropagate_Event_GenericInner",

		Family: TypeFamily::Enum::Event,

		Category: TypeCategory::Enum::Event,

		MetaType: MetaType::Enum::Event,

		Roles: Roles_Event,

		Capabilities: Capabilities_Event,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Generic inner declaration renamed to the module-derived semantic canonical name and propagated by task-223..228; old-name record retained for traceability; canonical names enforced by the migration validation gate.",
	},
	MigrationClassification::Struct {
		ID: "Migrated_RenamePropagate_Information_GenericInner",

		Family: TypeFamily::Enum::Information,

		Category: TypeCategory::Enum::Information,

		MetaType: MetaType::Enum::Information,

		Roles: Roles_Information,

		Capabilities: Capabilities_Information,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Generic inner declaration renamed to the module-derived semantic canonical name and propagated by task-223..228; old-name record retained for traceability; canonical names enforced by the migration validation gate.",
	},
	MigrationClassification::Struct {
		ID: "Migrated_RenamePropagate_Scope_GenericInner",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Scope,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Generic inner declaration renamed to the module-derived semantic canonical name and propagated by task-223..228; old-name record retained for traceability; canonical names enforced by the migration validation gate.",
	},
	MigrationClassification::Struct {
		ID: "Migrated_RenamePropagate_Collection_GenericInner",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Collection,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Generic inner declaration renamed to the module-derived semantic canonical name and propagated by task-223..228; old-name record retained for traceability; canonical names enforced by the migration validation gate.",
	},
	MigrationClassification::Struct {
		ID: "Migrated_RenamePropagate_Schema_GenericInner",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Schema,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Generic inner declaration renamed to the module-derived semantic canonical name and propagated by task-223..228; old-name record retained for traceability; canonical names enforced by the migration validation gate.",
	},
	MigrationClassification::Struct {
		ID: "Migrated_RenamePropagate_Property_GenericInner",

		Family: TypeFamily::Enum::Property,

		Category: TypeCategory::Enum::Property,

		MetaType: MetaType::Enum::Property,

		Roles: Roles_Property,

		Capabilities: Capabilities_Property,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Generic inner declaration renamed to the module-derived semantic canonical name and propagated by task-223..228; old-name record retained for traceability; canonical names enforced by the migration validation gate.",
	},
	MigrationClassification::Struct {
		ID: "Migrated_RenamePropagate_Group_GenericInner",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Group,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Generic inner declaration renamed to the module-derived semantic canonical name and propagated by task-223..228; old-name record retained for traceability; canonical names enforced by the migration validation gate.",
	},
	MigrationClassification::Struct {
		ID: "Migrated_RenamePropagate_Field_GenericInner",

		Family: TypeFamily::Enum::Property,

		Category: TypeCategory::Enum::Field,

		MetaType: MetaType::Enum::Property,

		Roles: Roles_Property,

		Capabilities: Capabilities_Property,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Generic inner declaration renamed to the module-derived semantic canonical name and propagated by task-223..228; old-name record retained for traceability; canonical names enforced by the migration validation gate.",
	},
	MigrationClassification::Struct {
		ID: "Migrated_RenamePropagate_Environment_GenericInner",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Environment,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Generic inner declaration renamed to the module-derived semantic canonical name and propagated by task-223..228; old-name record retained for traceability; canonical names enforced by the migration validation gate.",
	},
	MigrationClassification::Struct {
		ID: "Migrated_RenamePropagate_Transformation_GenericInner",

		Family: TypeFamily::Enum::Transformation,

		Category: TypeCategory::Enum::Transformation,

		MetaType: MetaType::Enum::Transformation,

		Roles: Roles_Transformation,

		Capabilities: Capabilities_Transformation,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Generic inner declaration renamed to the module-derived semantic canonical name and propagated by task-223..228; old-name record retained for traceability; canonical names enforced by the migration validation gate.",
	},
	MigrationClassification::Struct {
		ID: "Migrated_RenamePropagate_Link_GenericInner",

		Family: TypeFamily::Enum::Relation,

		Category: TypeCategory::Enum::Link,

		MetaType: MetaType::Enum::Relation,

		Roles: Roles_Relation,

		Capabilities: Capabilities_Relation,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Generic inner declaration renamed to the module-derived semantic canonical name and propagated by task-223..228; old-name record retained for traceability; canonical names enforced by the migration validation gate.",
	},
	MigrationClassification::Struct {
		ID: "Migrated_RenamePropagate_Declaration_GenericInner",

		Family: TypeFamily::Enum::Information,

		Category: TypeCategory::Enum::Declaration,

		MetaType: MetaType::Enum::Information,

		Roles: Roles_Information,

		Capabilities: Capabilities_Information,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Generic inner declaration renamed to the module-derived semantic canonical name and propagated by task-223..228; old-name record retained for traceability; canonical names enforced by the migration validation gate.",
	},
	MigrationClassification::Struct {
		ID: "Migrated_RenamePropagate_Placeholder_GenericInner",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Placeholder,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Generic inner declaration renamed to the module-derived semantic canonical name and propagated by task-223..228; old-name record retained for traceability; canonical names enforced by the migration validation gate.",
	},
	MigrationClassification::Struct {
		ID: "Migrated_RenamePropagate_Emanation_GenericInner",

		Family: TypeFamily::Enum::Emanation,

		Category: TypeCategory::Enum::Emanation,

		MetaType: MetaType::Enum::Emanation,

		Roles: Roles_Emanation,

		Capabilities: Capabilities_Emanation,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Generic inner declaration renamed to the module-derived semantic canonical name and propagated by task-223..228; old-name record retained for traceability; canonical names enforced by the migration validation gate.",
	},
	MigrationClassification::Struct {
		ID: "Migrated_RenamePropagate_Storage_GenericInner",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Storage,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Generic inner declaration renamed to the module-derived semantic canonical name and propagated by task-223..228; old-name record retained for traceability; canonical names enforced by the migration validation gate.",
	},
	MigrationClassification::Struct {
		ID: "Migrated_RenamePropagate_Statement_GenericInner",

		Family: TypeFamily::Enum::Information,

		Category: TypeCategory::Enum::Statement,

		MetaType: MetaType::Enum::Information,

		Roles: Roles_Information,

		Capabilities: Capabilities_Information,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Generic inner declaration renamed to the module-derived semantic canonical name and propagated by task-223..228; old-name record retained for traceability; canonical names enforced by the migration validation gate.",
	},
	MigrationClassification::Struct {
		ID: "Migrated_RenamePropagate_Namespace_GenericInner",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Namespace,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Generic inner declaration renamed to the module-derived semantic canonical name and propagated by task-223..228; old-name record retained for traceability; canonical names enforced by the migration validation gate.",
	},
	MigrationClassification::Struct {
		ID: "Migrated_RenamePropagate_Domain_GenericInner",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Domain,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Generic inner declaration renamed to the module-derived semantic canonical name and propagated by task-223..228; old-name record retained for traceability; canonical names enforced by the migration validation gate.",
	},
	MigrationClassification::Struct {
		ID: "Migrated_RenamePropagate_Repository_GenericInner",

		Family: TypeFamily::Enum::Structure,

		Category: TypeCategory::Enum::Repository,

		MetaType: MetaType::Enum::Structure,

		Roles: Roles_Structure,

		Capabilities: Capabilities_Structure,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Generic inner declaration renamed to the module-derived semantic canonical name and propagated by task-223..228; old-name record retained for traceability; canonical names enforced by the migration validation gate.",
	},
	MigrationClassification::Struct {
		ID: "Migrated_RenamePropagate_Warning_GenericInner",

		Family: TypeFamily::Enum::Information,

		Category: TypeCategory::Enum::Warning,

		MetaType: MetaType::Enum::Information,

		Roles: Roles_Information,

		Capabilities: Capabilities_Information,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Generic inner declaration renamed to the module-derived semantic canonical name and propagated by task-223..228; old-name record retained for traceability; canonical names enforced by the migration validation gate.",
	},
	MigrationClassification::Struct {
		ID: "Migrated_RenamePropagate_Instance_GenericInner",

		Family: TypeFamily::Enum::Entity,

		Category: TypeCategory::Enum::Instance,

		MetaType: MetaType::Enum::Entity,

		Roles: Roles_Entity,

		Capabilities: Capabilities_Entity,

		Compatibility: CompatibilityRequirement::Enum::RenamePropagate,

		Status: MigrationStatus::Enum::Migrated,

		Rationale: "Generic inner declaration renamed to the module-derived semantic canonical name and propagated by task-223..228; old-name record retained for traceability; canonical names enforced by the migration validation gate.",
	},
];

/// Looks up one classification group by id.
pub fn Get(
	ID: ClassificationID,
) -> Option<&'static MigrationClassification::Struct> {
	GROUPS.iter().find(|Each| Each.ID == ID)
}

use crate::Ontology::{
	Capabilities::Capability,
	Classification::{MetaType, TypeCategory, TypeFamily, TypeRole},
};
use super::{Compatibility::CompatibilityRequirement, Status::MigrationStatus};
