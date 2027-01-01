//! # Carrier::FunctionalityModel: canonical Functionality descriptor, family taxonomy and registry view
//!
//! ## Contract
//!
//! - `Functionality = Container<FunctionalityKind>` is the ONE canonical row
//!   for every piece of first-party functionality: commands, queries, handlers,
//!   providers, services, effects, states, views, renderers, compilers,
//!   schedulers, transports, validators, generators, tests, tooling, builds,
//!   projections, stores, resolvers, channels, policies, extensions, agencies,
//!   workbenches, components, formats and documentation.
//! - `FunctionalityFamily::Enum` is the closed functionality taxonomy; every
//!   family maps to the canonical Ontology
//!   `MetaType`/`TypeCategory`/`Capability` and to its default shared
//!   operational primitive (`FunctionalityPrimitive::Enum`), so there is no
//!   parallel classification.
//! - `FunctionalityFields::Struct` carries typed slots only: identity, name,
//!   family, plane, owner, primitive, source, generation, lifecycle state
//!   (`NoticeStatus::Enum`, never a parallel status enum), capabilities
//!   (`Ontology::Capability::SchemeCapabilityEnum`), portable weight, evidence and optional
//!   surface link.
//! - `FunctionalityRegistry = Container<FunctionalityRegistryKind>` is one
//!   typed view over `Functionality` rows keyed by ID in an ordered
//!   `BBTreeMap`; `To_TypeRegistry` projects every functionality to a canonical
//!   Ontology `TypeDescriptor` row (one classification, no duplicate registry),
//!   `Measure` returns the Container single-unit measurement
//!   (Count/Weight/Coverage/ Fulfillment/Support_Score/Disabled) and `Validate`
//!   checks every row.
//! - `FunctionalitySeed` is the procedural feed: owner projections (Surface
//!   rows, validator rows, generator rows, matrix rows) build seeds and call
//!   `Into_Functionality`; no hand-maintained functionality table exists.
//! - Closed families are declared through `Define_Closed_Module!` (one owner
//!   for ALL/As_Str/From_Str).
//!
//! ## Limits
//!
//! - Declaration, registry view, classification projection and measurement
//!   only; generation stays with Maintain codegen/derivation and persistence
//!   with Store::Derived.

crate::Define_Closed_Module!(
	FunctionalityFamily,

	Default = Command,

	Command,

	Query,

	Handler,

	Provider,

	Service,

	Effect,

	State,

	View,

	Renderer,

	Compiler,

	Scheduler,

	Transport,

	Validator,

	Generator,

	Test,

	Tooling,

	Build,

	Projection,

	Store,

	Resolver,

	Channel,

	Policy,

	Extension,

	Agency,

	Workbench,

	Component,

	Format,

	Documentation
);

impl FunctionalityFamily::Enum {

	/// Canonical Ontology meta-type of this family.
	pub const fn MetaType(self) -> crate::Ontology::MetaType::Enum {
		match self {
			FunctionalityFamily::Enum::Command => {
				crate::Ontology::MetaType::Enum::Process
			},

			FunctionalityFamily::Enum::Query => {
				crate::Ontology::MetaType::Enum::Function
			},

			FunctionalityFamily::Enum::Handler => {
				crate::Ontology::MetaType::Enum::Process
			},

			FunctionalityFamily::Enum::Provider => {
				crate::Ontology::MetaType::Enum::Process
			},

			FunctionalityFamily::Enum::Service => {
				crate::Ontology::MetaType::Enum::Process
			},

			FunctionalityFamily::Enum::Effect => {
				crate::Ontology::MetaType::Enum::Transformation
			},

			FunctionalityFamily::Enum::State => {
				crate::Ontology::MetaType::Enum::State
			},

			FunctionalityFamily::Enum::View => {
				crate::Ontology::MetaType::Enum::Function
			},

			FunctionalityFamily::Enum::Renderer => {
				crate::Ontology::MetaType::Enum::Function
			},

			FunctionalityFamily::Enum::Compiler => {
				crate::Ontology::MetaType::Enum::Function
			},

			FunctionalityFamily::Enum::Scheduler => {
				crate::Ontology::MetaType::Enum::Process
			},

			FunctionalityFamily::Enum::Transport => {
				crate::Ontology::MetaType::Enum::Process
			},

			FunctionalityFamily::Enum::Validator => {
				crate::Ontology::MetaType::Enum::Constraint
			},

			FunctionalityFamily::Enum::Generator => {
				crate::Ontology::MetaType::Enum::Process
			},

			FunctionalityFamily::Enum::Test => {
				crate::Ontology::MetaType::Enum::Constraint
			},

			FunctionalityFamily::Enum::Tooling => {
				crate::Ontology::MetaType::Enum::Process
			},

			FunctionalityFamily::Enum::Build => {
				crate::Ontology::MetaType::Enum::Process
			},

			FunctionalityFamily::Enum::Projection => {
				crate::Ontology::MetaType::Enum::Function
			},

			FunctionalityFamily::Enum::Store => {
				crate::Ontology::MetaType::Enum::Structure
			},

			FunctionalityFamily::Enum::Resolver => {
				crate::Ontology::MetaType::Enum::Process
			},

			FunctionalityFamily::Enum::Channel => {
				crate::Ontology::MetaType::Enum::Process
			},

			FunctionalityFamily::Enum::Policy => {
				crate::Ontology::MetaType::Enum::Constraint
			},

			FunctionalityFamily::Enum::Extension => {
				crate::Ontology::MetaType::Enum::Structure
			},

			FunctionalityFamily::Enum::Agency => {
				crate::Ontology::MetaType::Enum::Process
			},

			FunctionalityFamily::Enum::Workbench => {
				crate::Ontology::MetaType::Enum::Structure
			},

			FunctionalityFamily::Enum::Component => {
				crate::Ontology::MetaType::Enum::Structure
			},

			FunctionalityFamily::Enum::Format => {
				crate::Ontology::MetaType::Enum::Function
			},

			FunctionalityFamily::Enum::Documentation => {
				crate::Ontology::MetaType::Enum::Information
			},
		}
	}

	/// Canonical Ontology type category of this family.
	pub const fn Category(self) -> crate::Ontology::TypeCategory::Enum {
		match self {
			FunctionalityFamily::Enum::Command => {
				crate::Ontology::TypeCategory::Enum::Process
			},

			FunctionalityFamily::Enum::Query => {
				crate::Ontology::TypeCategory::Enum::Function
			},

			FunctionalityFamily::Enum::Handler => {
				crate::Ontology::TypeCategory::Enum::Process
			},

			FunctionalityFamily::Enum::Provider => {
				crate::Ontology::TypeCategory::Enum::Process
			},

			FunctionalityFamily::Enum::Service => {
				crate::Ontology::TypeCategory::Enum::Process
			},

			FunctionalityFamily::Enum::Effect => {
				crate::Ontology::TypeCategory::Enum::Transformation
			},

			FunctionalityFamily::Enum::State => {
				crate::Ontology::TypeCategory::Enum::State
			},

			FunctionalityFamily::Enum::View => {
				crate::Ontology::TypeCategory::Enum::Function
			},

			FunctionalityFamily::Enum::Renderer => {
				crate::Ontology::TypeCategory::Enum::Function
			},

			FunctionalityFamily::Enum::Compiler => {
				crate::Ontology::TypeCategory::Enum::Function
			},

			FunctionalityFamily::Enum::Scheduler => {
				crate::Ontology::TypeCategory::Enum::Process
			},

			FunctionalityFamily::Enum::Transport => {
				crate::Ontology::TypeCategory::Enum::Channel
			},

			FunctionalityFamily::Enum::Validator => {
				crate::Ontology::TypeCategory::Enum::Constraint
			},

			FunctionalityFamily::Enum::Generator => {
				crate::Ontology::TypeCategory::Enum::Process
			},

			FunctionalityFamily::Enum::Test => {
				crate::Ontology::TypeCategory::Enum::Constraint
			},

			FunctionalityFamily::Enum::Tooling => {
				crate::Ontology::TypeCategory::Enum::Process
			},

			FunctionalityFamily::Enum::Build => {
				crate::Ontology::TypeCategory::Enum::Process
			},

			FunctionalityFamily::Enum::Projection => {
				crate::Ontology::TypeCategory::Enum::Function
			},

			FunctionalityFamily::Enum::Store => {
				crate::Ontology::TypeCategory::Enum::Storage
			},

			FunctionalityFamily::Enum::Resolver => {
				crate::Ontology::TypeCategory::Enum::Process
			},

			FunctionalityFamily::Enum::Channel => {
				crate::Ontology::TypeCategory::Enum::Channel
			},

			FunctionalityFamily::Enum::Policy => {
				crate::Ontology::TypeCategory::Enum::Constraint
			},

			FunctionalityFamily::Enum::Extension => {
				crate::Ontology::TypeCategory::Enum::Composite
			},

			FunctionalityFamily::Enum::Agency => {
				crate::Ontology::TypeCategory::Enum::Process
			},

			FunctionalityFamily::Enum::Workbench => {
				crate::Ontology::TypeCategory::Enum::Composite
			},

			FunctionalityFamily::Enum::Component => {
				crate::Ontology::TypeCategory::Enum::Composite
			},

			FunctionalityFamily::Enum::Format => {
				crate::Ontology::TypeCategory::Enum::Function
			},

			FunctionalityFamily::Enum::Documentation => {
				crate::Ontology::TypeCategory::Enum::Report
			},
		}
	}

	/// Canonical Ontology capability carried by this family.
	pub const fn Capability(self) -> crate::Ontology::Capability::Enum {
		match self {
			FunctionalityFamily::Enum::Command => {
				crate::Ontology::Capability::Enum::Transform
			},

			FunctionalityFamily::Enum::Query => {
				crate::Ontology::Capability::Enum::Observe
			},

			FunctionalityFamily::Enum::Handler => {
				crate::Ontology::Capability::Enum::Transform
			},

			FunctionalityFamily::Enum::Provider => {
				crate::Ontology::Capability::Enum::Transform
			},

			FunctionalityFamily::Enum::Service => {
				crate::Ontology::Capability::Enum::Transform
			},

			FunctionalityFamily::Enum::Effect => {
				crate::Ontology::Capability::Enum::Transform
			},

			FunctionalityFamily::Enum::State => {
				crate::Ontology::Capability::Enum::Store
			},

			FunctionalityFamily::Enum::View => {
				crate::Ontology::Capability::Enum::Observe
			},

			FunctionalityFamily::Enum::Renderer => {
				crate::Ontology::Capability::Enum::Generate
			},

			FunctionalityFamily::Enum::Compiler => {
				crate::Ontology::Capability::Enum::Generate
			},

			FunctionalityFamily::Enum::Scheduler => {
				crate::Ontology::Capability::Enum::Organize
			},

			FunctionalityFamily::Enum::Transport => {
				crate::Ontology::Capability::Enum::Notify
			},

			FunctionalityFamily::Enum::Validator => {
				crate::Ontology::Capability::Enum::Observe
			},

			FunctionalityFamily::Enum::Generator => {
				crate::Ontology::Capability::Enum::Generate
			},

			FunctionalityFamily::Enum::Test => {
				crate::Ontology::Capability::Enum::Observe
			},

			FunctionalityFamily::Enum::Tooling => {
				crate::Ontology::Capability::Enum::Transform
			},

			FunctionalityFamily::Enum::Build => {
				crate::Ontology::Capability::Enum::Generate
			},

			FunctionalityFamily::Enum::Projection => {
				crate::Ontology::Capability::Enum::Generate
			},

			FunctionalityFamily::Enum::Store => {
				crate::Ontology::Capability::Enum::Store
			},

			FunctionalityFamily::Enum::Resolver => {
				crate::Ontology::Capability::Enum::Transform
			},

			FunctionalityFamily::Enum::Channel => {
				crate::Ontology::Capability::Enum::Notify
			},

			FunctionalityFamily::Enum::Policy => {
				crate::Ontology::Capability::Enum::Reference
			},

			FunctionalityFamily::Enum::Extension => {
				crate::Ontology::Capability::Enum::Contain
			},

			FunctionalityFamily::Enum::Agency => {
				crate::Ontology::Capability::Enum::Transform
			},

			FunctionalityFamily::Enum::Workbench => {
				crate::Ontology::Capability::Enum::Contain
			},

			FunctionalityFamily::Enum::Component => {
				crate::Ontology::Capability::Enum::Contain
			},

			FunctionalityFamily::Enum::Format => {
				crate::Ontology::Capability::Enum::Transform
			},

			FunctionalityFamily::Enum::Documentation => {
				crate::Ontology::Capability::Enum::Reference
			},
		}
	}

	/// Default shared operational primitive of this family.
	pub const fn Default_Primitive(self) -> FunctionalityPrimitive::Enum {
		match self {
			FunctionalityFamily::Enum::Command => {
				FunctionalityPrimitive::Enum::Container
			},

			FunctionalityFamily::Enum::Query => {
				FunctionalityPrimitive::Enum::Container
			},

			FunctionalityFamily::Enum::Handler => {
				FunctionalityPrimitive::Enum::Container
			},

			FunctionalityFamily::Enum::Provider => {
				FunctionalityPrimitive::Enum::Container
			},

			FunctionalityFamily::Enum::Service => {
				FunctionalityPrimitive::Enum::Container
			},

			FunctionalityFamily::Enum::Effect => {
				FunctionalityPrimitive::Enum::Container
			},

			FunctionalityFamily::Enum::State => {
				FunctionalityPrimitive::Enum::Container
			},

			FunctionalityFamily::Enum::View => {
				FunctionalityPrimitive::Enum::Container
			},

			FunctionalityFamily::Enum::Renderer => {
				FunctionalityPrimitive::Enum::Projector
			},

			FunctionalityFamily::Enum::Compiler => {
				FunctionalityPrimitive::Enum::Generator
			},

			FunctionalityFamily::Enum::Scheduler => {
				FunctionalityPrimitive::Enum::Scheduler
			},

			FunctionalityFamily::Enum::Transport => {
				FunctionalityPrimitive::Enum::Channel
			},

			FunctionalityFamily::Enum::Validator => {
				FunctionalityPrimitive::Enum::Validator
			},

			FunctionalityFamily::Enum::Generator => {
				FunctionalityPrimitive::Enum::Generator
			},

			FunctionalityFamily::Enum::Test => {
				FunctionalityPrimitive::Enum::Validator
			},

			FunctionalityFamily::Enum::Tooling => {
				FunctionalityPrimitive::Enum::Container
			},

			FunctionalityFamily::Enum::Build => {
				FunctionalityPrimitive::Enum::Generator
			},

			FunctionalityFamily::Enum::Projection => {
				FunctionalityPrimitive::Enum::Projector
			},

			FunctionalityFamily::Enum::Store => {
				FunctionalityPrimitive::Enum::Store
			},

			FunctionalityFamily::Enum::Resolver => {
				FunctionalityPrimitive::Enum::Resolver
			},

			FunctionalityFamily::Enum::Channel => {
				FunctionalityPrimitive::Enum::Channel
			},

			FunctionalityFamily::Enum::Policy => {
				FunctionalityPrimitive::Enum::Validator
			},

			FunctionalityFamily::Enum::Extension => {
				FunctionalityPrimitive::Enum::Container
			},

			FunctionalityFamily::Enum::Agency => {
				FunctionalityPrimitive::Enum::Container
			},

			FunctionalityFamily::Enum::Workbench => {
				FunctionalityPrimitive::Enum::Container
			},

			FunctionalityFamily::Enum::Component => {
				FunctionalityPrimitive::Enum::Container
			},

			FunctionalityFamily::Enum::Format => {
				FunctionalityPrimitive::Enum::Projector
			},

			FunctionalityFamily::Enum::Documentation => {
				FunctionalityPrimitive::Enum::Container
			},
		}
	}

	/// Classifies one Ontology meta-type into its default functionality family.
	pub const fn From_MetaType(Value: crate::Ontology::MetaType::Enum) -> Self {
		match Value {
			crate::Ontology::MetaType::Enum::Entity => {
				FunctionalityFamily::Enum::Component
			},

			crate::Ontology::MetaType::Enum::Process => {
				FunctionalityFamily::Enum::Service
			},

			crate::Ontology::MetaType::Enum::State => {
				FunctionalityFamily::Enum::State
			},

			crate::Ontology::MetaType::Enum::Event => {
				FunctionalityFamily::Enum::Effect
			},

			crate::Ontology::MetaType::Enum::Relation => {
				FunctionalityFamily::Enum::Channel
			},

			crate::Ontology::MetaType::Enum::Property => {
				FunctionalityFamily::Enum::Policy
			},

			crate::Ontology::MetaType::Enum::Structure => {
				FunctionalityFamily::Enum::Store
			},

			crate::Ontology::MetaType::Enum::Function => {
				FunctionalityFamily::Enum::View
			},

			crate::Ontology::MetaType::Enum::Constraint => {
				FunctionalityFamily::Enum::Validator
			},

			crate::Ontology::MetaType::Enum::Modality => {
				FunctionalityFamily::Enum::Policy
			},

			crate::Ontology::MetaType::Enum::Information => {
				FunctionalityFamily::Enum::Documentation
			},

			crate::Ontology::MetaType::Enum::Semantic => {
				FunctionalityFamily::Enum::View
			},

			crate::Ontology::MetaType::Enum::Cognitive => {
				FunctionalityFamily::Enum::Handler
			},

			crate::Ontology::MetaType::Enum::Transformation => {
				FunctionalityFamily::Enum::Effect
			},

			crate::Ontology::MetaType::Enum::Emanation => {
				FunctionalityFamily::Enum::Renderer
			},

			crate::Ontology::MetaType::Enum::Severance => {
				FunctionalityFamily::Enum::Policy
			},
		}
	}
}

crate::Define_Closed_Module!(
	FunctionalityPrimitive,

	Default = Container,

	Container,

	Link,

	Facet,

	Channel,

	Placeholder,

	Atom,

	Measurement,

	Queue,

	Lane,

	Scheduler,

	Cache,

	Store,

	Validator,

	Gate,

	Generator,

	Projector,

	Resolver,

	Cursor,

	Router,

	Dispatcher
);

crate::Define_Closed_Module!(
	FunctionalityPlane,

	Default = Build,

	Build,

	Product,

	Crate,

	Element,

	Substrate
);

crate::Define_Closed_Module!(
	FunctionalityGeneration,

	Default = Declared,

	Declared,

	Derived,

	Generated,

	Runtime
);

impl FunctionalityGeneration::Enum {

	/// Whether this generation mode is procedurally produced.
	pub const fn Is_Procedural(self) -> bool {
		matches!(
			self,

			FunctionalityGeneration::Enum::Derived
				| FunctionalityGeneration::Enum::Generated
		)
	}
}

/// Typed body row of one `Functionality` Container.
pub mod FunctionalityFields {
	/// One functionality row: identity, family, plane, owner, primitive,
	/// source, generation, lifecycle state, capabilities, weight, evidence and
	/// optional surface link.
	#[derive(
		Debug,
		Clone,
		PartialEq,
		Eq,
		Default,
		serde::Serialize,
		serde::Deserialize,
	)]
	pub struct Struct {
		/// Stable functionality identity (`<Family>:<Name>` or owner-qualified
		/// id).
		pub ID: String,
		/// Canonical functionality name.
		pub Name: String,
		/// Closed functionality family.
		pub Family: super::FunctionalityFamily::Enum,
		/// Closed owning plane.
		pub Plane: super::FunctionalityPlane::Enum,
		/// Owning crate/module/Element.
		pub Owner: String,
		/// Shared operational primitive that realizes this functionality.
		pub Primitive: super::FunctionalityPrimitive::Enum,
		/// Owning source path/module or producer.
		pub Source: String,
		/// How this functionality is produced.
		pub Generation: super::FunctionalityGeneration::Enum,
		/// Canonical lifecycle state (reuses `NoticeStatus::Enum`; no parallel
		/// status enum).
		pub State: crate::NoticeStatus::Enum,
		/// Capabilities carried by this functionality.
		pub Capabilities: Vec<crate::Ontology::Capability::Enum>,
		/// Portable weight (complexity x usage x risk).
		pub Weight: u32,
		/// Evidence/certificate/gate anchor.
		pub Evidence: String,
		/// Optional linked Surface descriptor identity (empty when none).
		pub Surface: String,
	}
}

/// Validates one functionality body: identity, name, owner and source are
/// required and at least one capability is carried.
pub fn Validate_Functionality(
	Body: &FunctionalityFields::Struct,
) -> Result<(), String> {
	if Body.ID.trim().is_empty() {
		return Err(String::from("functionality: id must not be empty"));
	}
	if Body.Name.trim().is_empty() {
		return Err(String::from("functionality: name must not be empty"));
	}
	if Body.Owner.trim().is_empty() {
		return Err(String::from("functionality: owner must not be empty"));
	}
	if Body.Source.trim().is_empty() {
		return Err(String::from("functionality: source must not be empty"));
	}
	if Body.Capabilities.is_empty() {
		return Err(String::from(
			"functionality: at least one capability is required",
		));
	}
	Ok(())
}

crate::Define_Container_Kind!(
	FunctionalityKind,
	"Functionality",
	FunctionalityFields::Struct,
	Validate_Functionality
);
/// Canonical functionality row: `Functionality = Container<FunctionalityKind>`.
pub type Functionality = crate::Container<FunctionalityKind>;
/// Alias: `FunctionalityRow` is the typed functionality body row.
pub type FunctionalityRow = FunctionalityFields::Struct;

impl Functionality {
	/// Builds one functionality row with family defaults for primitive,
	/// capabilities and weight.
	pub fn New(
		ID: &str,
		Name: &str,
		Family: FunctionalityFamily::Enum,
		Plane: FunctionalityPlane::Enum,
		Owner: &str,
		Source: &str,
	) -> Self {
		let Body = FunctionalityFields::Struct {
			ID: ID.to_string(),
			Name: Name.to_string(),
			Family,
			Plane,
			Owner: Owner.to_string(),
			Primitive: Family.Default_Primitive(),
			Source: Source.to_string(),
			Generation: FunctionalityGeneration::Enum::Declared,
			State: crate::NoticeStatus::Enum::Implemented,
			Capabilities: vec![Family.Capability()],
			Weight: 1,
			Evidence: String::new(),
			Surface: String::new(),
		};
		Self::From_Body(ID.to_string(), Body)
	}
	/// Whether the functionality is implemented/reachable/verified.
	pub fn Is_Implemented(&self) -> bool {
		matches!(
			self.Body.State,
			crate::NoticeStatus::Enum::Implemented
				| crate::NoticeStatus::Enum::Reachable
				| crate::NoticeStatus::Enum::Verified
		)
	}
	/// Whether the functionality is a declared/descriptive or fallback
	/// placeholder.
	pub fn Is_Placeholder(&self) -> bool {
		matches!(
			self.Body.State,
			crate::NoticeStatus::Enum::Declared
				| crate::NoticeStatus::Enum::Described
				| crate::NoticeStatus::Enum::Stub
				| crate::NoticeStatus::Enum::FallbackOnly
		)
	}
	/// Whether the functionality is missing or disabled.
	pub fn Is_Missing(&self) -> bool {
		matches!(
			self.Body.State,
			crate::NoticeStatus::Enum::Missing
				| crate::NoticeStatus::Enum::Disabled
		)
	}
	/// Counts this functionality as one Container unit (1 C).
	pub fn Container_Count(&self) -> crate::ContainerCount {
		crate::ContainerCount::New(1)
	}
	/// Portable weight of this functionality.
	pub fn Container_Weight(&self) -> crate::ContainerWeight {
		crate::ContainerWeight::New(self.Body.Weight as u64)
	}
	/// Projects this functionality to the canonical Ontology `TypeDescriptor`
	/// row (one classification, no parallel registry).
	pub fn To_TypeDescriptor(&self) -> crate::Ontology::TypeDescriptor {
		let Family = self.Body.Family;
		let mut Descriptor = crate::Ontology::TypeDescriptor::New(
			format!("Functionality:{}", self.Body.ID),
			self.Body.Name.clone(),
			Family.MetaType().Family(),
			Family.Category(),
			Family.MetaType(),
		)
		.With_Role(crate::Ontology::TypeRole::Enum::Subject)
		.With_Alias(format!("Functionality:{}", self.Body.ID));
		for Value in &self.Body.Capabilities {
			Descriptor = Descriptor.With_Capability(*Value);
		}
		Descriptor.With_Field(crate::Ontology::TypeField {
			Name: String::from("Owner"),
			Type: String::from("Text"),
			Role: crate::Ontology::TypeRole::Enum::Subject,
			Required: true,
			Cardinality: 1,
			Facet: crate::NoticeFacet::Enum::Metadata,
		})
	}
}

/// Typed body row of one `FunctionalityRegistry` Container: functionality rows
/// keyed by ID.
pub mod FunctionalityRegistryRow {
	use bbtree::unsync::BBTreeMap;
	/// One registry view row.
	#[derive(Debug, Clone, PartialEq, Eq, Default)]
	pub struct Struct {
		/// Stable registry identity.
		pub RegistryID: String,
		/// Canonical registry name.
		pub Name: String,
		/// Functionality rows keyed by their ID (ordered BBTreeMap, one
		/// owner).
		pub Rows: BBTreeMap<String, crate::Functionality>,
	}
}

/// Validates one functionality registry body: non-empty identity and every row
/// body valid.
pub fn Validate_Functionality_Registry(
	Body: &FunctionalityRegistryRow::Struct,
) -> Result<(), String> {
	if Body.RegistryID.trim().is_empty() {
		return Err(String::from(
			"functionality-registry: registry id must not be empty",
		));
	}
	for Row in Body.Rows.values() {
		Row.Validate()?;
	}
	Ok(())
}

crate::Define_Container_Kind!(
	FunctionalityRegistryKind,
	"FunctionalityRegistry",
	FunctionalityRegistryRow::Struct,
	Validate_Functionality_Registry
);
/// Canonical functionality registry view: `FunctionalityRegistry =
/// Container<FunctionalityRegistryKind>`.
pub type FunctionalityRegistry = crate::Container<FunctionalityRegistryKind>;

impl FunctionalityRegistry {
	/// Builds an empty canonical functionality registry view.
	pub fn New() -> Self {
		Self::From_Body(
			String::from("FunctionalityRegistry"),
			FunctionalityRegistryRow::Struct {
				RegistryID: String::from("FunctionalityRegistry"),
				Name: String::from("Functionality"),
				Rows: BBTreeMap::default(),
			},
		)
	}
	/// Builds a registry from typed functionality rows, keyed by each row's ID.
	pub fn From_Rows(Rows: Vec<Functionality>) -> Self {
		let mut Registry = Self::New();
		for Row in Rows {
			Registry.Register(Row);
		}
		Registry
	}
	/// Inserts or replaces one functionality row keyed by its ID.
	pub fn Register(&mut self, Row: Functionality) {
		let Key = Row.Body.ID.clone();
		let _ = self.Body.Rows.insert(Key, Row);
	}
	/// Builder form of `Register`.
	pub fn With(mut self, Row: Functionality) -> Self {
		self.Register(Row);
		self
	}
	/// Looks up one functionality by ID.
	pub fn Get(&self, ID: &str) -> Option<&Functionality> {
		self.Body.Rows.get(ID)
	}
	/// Whether one functionality exists for an ID.
	pub fn Contains(&self, ID: &str) -> bool {
		self.Body.Rows.get(ID).is_some()
	}
	/// Number of functionality rows.
	pub fn Len(&self) -> usize { self.Body.Rows.len() }
	/// Whether the registry holds no functionality rows.
	pub fn Is_Empty(&self) -> bool { self.Body.Rows.is_empty() }
	/// Every functionality row in ordered ID order.
	pub fn Rows(&self) -> Vec<&Functionality> {
		self.Body.Rows.values().collect()
	}
	/// Every registered functionality ID in ordered order.
	pub fn IDs(&self) -> Vec<String> {
		self.Body.Rows.values().map(|Each| Each.Body.ID.clone()).collect()
	}
	/// Functionality rows in one closed family.
	pub fn By_Family(
		&self,
		Family: FunctionalityFamily::Enum,
	) -> Vec<&Functionality> {
		self.Body
			.Rows
			.values()
			.filter(|Each| Each.Body.Family == Family)
			.collect()
	}
	/// Functionality rows in one closed plane.
	pub fn By_Plane(
		&self,
		Plane: FunctionalityPlane::Enum,
	) -> Vec<&Functionality> {
		self.Body
			.Rows
			.values()
			.filter(|Each| Each.Body.Plane == Plane)
			.collect()
	}
	/// Functionality rows owned by one owner.
	pub fn By_Owner(&self, Owner: &str) -> Vec<&Functionality> {
		self.Body
			.Rows
			.values()
			.filter(|Each| Each.Body.Owner == Owner)
			.collect()
	}
	/// Functionality rows realized by one primitive.
	pub fn By_Primitive(
		&self,
		Primitive: FunctionalityPrimitive::Enum,
	) -> Vec<&Functionality> {
		self.Body
			.Rows
			.values()
			.filter(|Each| Each.Body.Primitive == Primitive)
			.collect()
	}
	/// Functionality rows produced by one generation mode.
	pub fn By_Generation(
		&self,
		Generation: FunctionalityGeneration::Enum,
	) -> Vec<&Functionality> {
		self.Body
			.Rows
			.values()
			.filter(|Each| Each.Body.Generation == Generation)
			.collect()
	}
	/// Functionality rows in one lifecycle state.
	pub fn By_State(
		&self,
		State: crate::NoticeStatus::Enum,
	) -> Vec<&Functionality> {
		self.Body
			.Rows
			.values()
			.filter(|Each| Each.Body.State == State)
			.collect()
	}
	/// Projects every functionality to a canonical Ontology TypeRegistry (one
	/// classification).
	pub fn To_TypeRegistry(&self) -> crate::Ontology::TypeRegistry {
		crate::Ontology::TypeRegistry::From_Descriptors(
			self.Body
				.Rows
				.values()
				.map(|Each| Each.To_TypeDescriptor())
				.collect(),
		)
	}
	/// Measures the registry in Container units: count, weight, coverage,
	/// fulfillment, weighted score and disabled count.
	pub fn Measure(&self) -> crate::ContainerMeasure {
		let Total = crate::ContainerCount::New(self.Body.Rows.len() as u64);
		let mut Implemented = 0u64;
		let mut Verified = 0u64;
		let mut Disabled = 0u64;
		let mut Weight = 0u64;
		let mut Score = 0.0f64;
		for Row in self.Body.Rows.values() {
			if Row.Is_Implemented() {
				Implemented += 1;
			}
			if Row.Body.State == crate::NoticeStatus::Enum::Verified {
				Verified += 1;
			}
			if Row.Body.State == crate::NoticeStatus::Enum::Disabled {
				Disabled += 1;
			}
			Weight += Row.Body.Weight as u64;
			Score += Row.Body.State.Score() as f64 * Row.Body.Weight as f64;
		}
		let Weighted = if Weight == 0 { 0.0 } else { Score / Weight as f64 };
		crate::ContainerMeasure {
			Unit: crate::ContainerUnit,
			Count: Total,
			Weight: crate::ContainerWeight::New(Weight),
			Coverage: crate::ContainerRatio::Coverage(
				crate::ContainerCount::New(Implemented),
				Total,
			),
			Fulfillment: crate::ContainerRatio::Fulfillment(
				crate::ContainerCount::New(Verified),
				Total,
			),
			Support_Score: crate::ContainerScore::New(
				Weighted,
				crate::ContainerWeight::New(Weight),
			),
			Disabled: crate::ContainerCount::New(Disabled),
		}
	}
}

/// Procedural feed for one functionality row: owner projections build seeds and
/// call `Into_Functionality`.
#[derive(Debug, Clone)]
pub struct FunctionalitySeed {
	/// Stable functionality identity.
	pub ID: String,
	/// Canonical functionality name.
	pub Name: String,
	/// Closed functionality family.
	pub Family: FunctionalityFamily::Enum,
	/// Closed owning plane.
	pub Plane: FunctionalityPlane::Enum,
	/// Owning crate/module/Element.
	pub Owner: String,
	/// Owning source path/module or producer.
	pub Source: String,
	/// Optional primitive override (defaults from family).
	pub Primitive: Option<FunctionalityPrimitive::Enum>,
	/// Optional generation override (defaults to Derived).
	pub Generation: Option<FunctionalityGeneration::Enum>,
	/// Optional state override (defaults to Implemented).
	pub State: Option<crate::NoticeStatus::Enum>,
	/// Capabilities (defaults to the family capability).
	pub Capabilities: Vec<crate::Ontology::Capability::Enum>,
	/// Portable weight (0 defaults to 1).
	pub Weight: u32,
	/// Evidence/certificate/gate anchor.
	pub Evidence: String,
	/// Optional linked Surface descriptor identity.
	pub Surface: String,
}
impl FunctionalitySeed {
	/// Builds one seed with family defaults and no optional overrides.
	pub fn New(
		ID: &str,
		Name: &str,
		Family: FunctionalityFamily::Enum,
		Plane: FunctionalityPlane::Enum,
		Owner: &str,
		Source: &str,
	) -> Self {
		Self {
			ID: ID.to_string(),
			Name: Name.to_string(),
			Family,
			Plane,
			Owner: Owner.to_string(),
			Source: Source.to_string(),
			Primitive: None,
			Generation: None,
			State: None,
			Capabilities: Vec::new(),
			Weight: 1,
			Evidence: String::new(),
			Surface: String::new(),
		}
	}
	/// Sets the primitive override.
	pub fn With_Primitive(
		mut self,
		Primitive: FunctionalityPrimitive::Enum,
	) -> Self {
		self.Primitive = Some(Primitive);
		self
	}
	/// Sets the generation override.
	pub fn With_Generation(
		mut self,
		Generation: FunctionalityGeneration::Enum,
	) -> Self {
		self.Generation = Some(Generation);
		self
	}
	/// Sets the lifecycle state override.
	pub fn With_State(mut self, State: crate::NoticeStatus::Enum) -> Self {
		self.State = Some(State);
		self
	}
	/// Sets the portable weight.
	pub fn With_Weight(mut self, Weight: u32) -> Self {
		self.Weight = Weight;
		self
	}
	/// Sets the evidence anchor.
	pub fn With_Evidence(mut self, Evidence: &str) -> Self {
		self.Evidence = Evidence.to_string();
		self
	}
	/// Sets the linked Surface descriptor identity.
	pub fn With_Surface(mut self, Surface: &str) -> Self {
		self.Surface = Surface.to_string();
		self
	}
	/// Builds the validated functionality row from this seed.
	pub fn Into_Functionality(self) -> Functionality {
		let Capabilities = if self.Capabilities.is_empty() {
			vec![self.Family.Capability()]
		} else {
			self.Capabilities
		};
		let Body = FunctionalityFields::Struct {
			ID: self.ID.clone(),
			Name: self.Name,
			Family: self.Family,
			Plane: self.Plane,
			Owner: self.Owner,
			Primitive: self
				.Primitive
				.unwrap_or(self.Family.Default_Primitive()),
			Source: self.Source,
			Generation: self
				.Generation
				.unwrap_or(FunctionalityGeneration::Enum::Derived),
			State: self.State.unwrap_or(crate::NoticeStatus::Enum::Implemented),
			Capabilities,
			Weight: if self.Weight == 0 { 1 } else { self.Weight },
			Evidence: self.Evidence,
			Surface: self.Surface,
		};
		Functionality::From_Body(self.ID, Body)
	}
}

use bbtree::unsync::BBTreeMap;
