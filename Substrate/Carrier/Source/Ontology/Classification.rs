//! # Carrier::Ontology::Classification: closed MetaType/TypeFamily/TypeCategory/TypeRole families
//!
//! ## Contract
//!
//! - `MetaType`, `TypeFamily`, `TypeCategory` and `TypeRole` are closed typed
//!   families (each with `ALL`, `As_Str`, `From_Str`); classification is
//!   metadata/facets, never an inheritance tree and never a parallel row type.
//! - A type carries multiple families/roles/capabilities;
//!   `TypeCategory::Family` maps every concrete category to its canonical
//!   family, and `MetaType`/`TypeFamily` map 1:1 by domain (Entity, Process,
//!   State, Event, Relation, Property, Structure, Function, Constraint,
//!   Modality, Information, Semantic, Cognitive, Transformation, Emanation,
//!   Severance).
//! - Structure family types: Container, Collection, Group, Aggregate,
//!   Composite, Namespace, Repository, Registry, Environment, Scope, Context,
//!   Domain, Enclosure, Storage, Partition, BoundaryContainer.
//! - Information family types: Notice, Notification, Announcement, Alert,
//!   Warning, Advisory, Message, Bulletin, Declaration, Disclosure, Statement,
//!   Report, Reminder, Signal, InformationNotice, SystemNotice, StatusNotice,
//!   LegalNotice.
//!
//! ## Limits
//!
//! - Closed classification only; descriptor rows and registry/graph views live
//!   in `Descriptor`/`Registry`; migration classification lives with the
//!   migration manifest.

// Closed meta-type family: the top-level semantic domain of one type
// descriptor.
crate::Define_Closed_Module!(
	MetaType,
	Default = Entity,
	Entity,
	Process,
	State,
	Event,
	Relation,
	Property,
	Structure,
	Function,
	Constraint,
	Modality,
	Information,
	Semantic,
	Cognitive,
	Transformation,
	Emanation,
	Severance
);

// Closed type family: the canonical grouping of a type descriptor.
crate::Define_Closed_Module!(
	TypeFamily,
	Default = Entity,
	Entity,
	Process,
	State,
	Event,
	Relation,
	Property,
	Structure,
	Function,
	Constraint,
	Modality,
	Information,
	Semantic,
	Cognitive,
	Transformation,
	Emanation,
	Severance
);

// Closed type category: the concrete classification of one type descriptor.
crate::Define_Closed_Module!(
	TypeCategory,
	Default = Entity,
	Entity,
	Process,
	State,
	Event,
	Relation,
	Property,
	Structure,
	Function,
	Constraint,
	Modality,
	Information,
	Semantic,
	Cognitive,
	Transformation,
	Emanation,
	Severance,
	Container,
	Collection,
	Group,
	Aggregate,
	Composite,
	Namespace,
	Repository,
	Registry,
	Environment,
	Scope,
	Context,
	Domain,
	Enclosure,
	Storage,
	Partition,
	BoundaryContainer,
	Notice,
	Notification,
	Announcement,
	Alert,
	Warning,
	Advisory,
	Message,
	Bulletin,
	Declaration,
	Disclosure,
	Statement,
	Report,
	Reminder,
	Signal,
	InformationNotice,
	SystemNotice,
	StatusNotice,
	LegalNotice,
	Link,
	Facet,
	Channel,
	Placeholder,
	Atom,
	Field,
	Slot,
	Schema,
	Instance,
	Graph,
	Universal,
	System,
	SystemDescriptor,
	Realization,
	Projection,
	FixedPoint,
	Certificate,
	Evidence,
	Equivalence,
	Parity,
	Conformance
);

// Closed type role: what a type plays in the Container/Notice algebra.
crate::Define_Closed_Module!(
	TypeRole,
	Default = Subject,
	Container,
	Contained,
	Origin,
	Manifestation,
	Observer,
	Communicator,
	Recipient,
	Actor,
	Subject
);

/// Closed-family projections: meta-type/family/category mappings and role
/// predicates (stay next to the family per Define_Closed_Module! contract).
impl MetaType::Enum {
	/// Canonical type family of this meta-type.
	pub const fn Family(self) -> TypeFamily::Enum {
		match self {
			Self::Entity => TypeFamily::Enum::Entity,

			Self::Process => TypeFamily::Enum::Process,

			Self::State => TypeFamily::Enum::State,

			Self::Event => TypeFamily::Enum::Event,

			Self::Relation => TypeFamily::Enum::Relation,

			Self::Property => TypeFamily::Enum::Property,

			Self::Structure => TypeFamily::Enum::Structure,

			Self::Function => TypeFamily::Enum::Function,

			Self::Constraint => TypeFamily::Enum::Constraint,

			Self::Modality => TypeFamily::Enum::Modality,

			Self::Information => TypeFamily::Enum::Information,

			Self::Semantic => TypeFamily::Enum::Semantic,

			Self::Cognitive => TypeFamily::Enum::Cognitive,

			Self::Transformation => TypeFamily::Enum::Transformation,

			Self::Emanation => TypeFamily::Enum::Emanation,

			Self::Severance => TypeFamily::Enum::Severance,
		}
	}

	/// Canonical default category of this meta-type.
	pub const fn Category(self) -> TypeCategory::Enum {
		match self {
			Self::Entity => TypeCategory::Enum::Entity,

			Self::Process => TypeCategory::Enum::Process,

			Self::State => TypeCategory::Enum::State,

			Self::Event => TypeCategory::Enum::Event,

			Self::Relation => TypeCategory::Enum::Relation,

			Self::Property => TypeCategory::Enum::Property,

			Self::Structure => TypeCategory::Enum::Structure,

			Self::Function => TypeCategory::Enum::Function,

			Self::Constraint => TypeCategory::Enum::Constraint,

			Self::Modality => TypeCategory::Enum::Modality,

			Self::Information => TypeCategory::Enum::Information,

			Self::Semantic => TypeCategory::Enum::Semantic,

			Self::Cognitive => TypeCategory::Enum::Cognitive,

			Self::Transformation => TypeCategory::Enum::Transformation,

			Self::Emanation => TypeCategory::Enum::Emanation,

			Self::Severance => TypeCategory::Enum::Severance,
		}
	}
}

/// Closed-family projections: family -> meta-type and default category.
impl TypeFamily::Enum {
	/// Canonical meta-type of this family.
	pub const fn MetaType(self) -> MetaType::Enum {
		match self {
			Self::Entity => MetaType::Enum::Entity,

			Self::Process => MetaType::Enum::Process,

			Self::State => MetaType::Enum::State,

			Self::Event => MetaType::Enum::Event,

			Self::Relation => MetaType::Enum::Relation,

			Self::Property => MetaType::Enum::Property,

			Self::Structure => MetaType::Enum::Structure,

			Self::Function => MetaType::Enum::Function,

			Self::Constraint => MetaType::Enum::Constraint,

			Self::Modality => MetaType::Enum::Modality,

			Self::Information => MetaType::Enum::Information,

			Self::Semantic => MetaType::Enum::Semantic,

			Self::Cognitive => MetaType::Enum::Cognitive,

			Self::Transformation => MetaType::Enum::Transformation,

			Self::Emanation => MetaType::Enum::Emanation,

			Self::Severance => MetaType::Enum::Severance,
		}
	}

	/// Canonical default category of this family.
	pub const fn Default_Category(self) -> TypeCategory::Enum {
		match self {
			Self::Entity => TypeCategory::Enum::Entity,

			Self::Process => TypeCategory::Enum::Process,

			Self::State => TypeCategory::Enum::State,

			Self::Event => TypeCategory::Enum::Event,

			Self::Relation => TypeCategory::Enum::Relation,

			Self::Property => TypeCategory::Enum::Property,

			Self::Structure => TypeCategory::Enum::Container,

			Self::Function => TypeCategory::Enum::Function,

			Self::Constraint => TypeCategory::Enum::Constraint,

			Self::Modality => TypeCategory::Enum::Modality,

			Self::Information => TypeCategory::Enum::Notice,

			Self::Semantic => TypeCategory::Enum::Semantic,

			Self::Cognitive => TypeCategory::Enum::Cognitive,

			Self::Transformation => TypeCategory::Enum::Transformation,

			Self::Emanation => TypeCategory::Enum::Emanation,

			Self::Severance => TypeCategory::Enum::Severance,
		}
	}
}

/// Closed-family projections: category -> family/meta-type and
/// Structure/Information predicates.
impl TypeCategory::Enum {
	/// Canonical family of this category.
	pub const fn Family(self) -> TypeFamily::Enum {
		match self {
			Self::Container
			| Self::Collection
			| Self::Group
			| Self::Aggregate
			| Self::Composite
			| Self::Namespace
			| Self::Repository
			| Self::Registry
			| Self::Environment
			| Self::Scope
			| Self::Context
			| Self::Domain
			| Self::Enclosure
			| Self::Storage
			| Self::Partition
			| Self::BoundaryContainer
			| Self::Structure
			| Self::Facet
			| Self::Placeholder
			| Self::Schema
			| Self::Graph
			| Self::System
			| Self::SystemDescriptor
			| Self::Realization
			| Self::Projection
			| Self::FixedPoint => TypeFamily::Enum::Structure,

			Self::Notice
			| Self::Notification
			| Self::Announcement
			| Self::Alert
			| Self::Warning
			| Self::Advisory
			| Self::Message
			| Self::Bulletin
			| Self::Declaration
			| Self::Disclosure
			| Self::Statement
			| Self::Report
			| Self::Reminder
			| Self::Signal
			| Self::InformationNotice
			| Self::SystemNotice
			| Self::StatusNotice
			| Self::LegalNotice
			| Self::Information
			| Self::Certificate
			| Self::Evidence => TypeFamily::Enum::Information,

			Self::Entity | Self::Instance | Self::Atom | Self::Universal => {
				TypeFamily::Enum::Entity
			},

			Self::Process | Self::Channel => TypeFamily::Enum::Process,

			Self::State => TypeFamily::Enum::State,

			Self::Event => TypeFamily::Enum::Event,

			Self::Relation
			| Self::Link
			| Self::Equivalence
			| Self::Parity
			| Self::Conformance => TypeFamily::Enum::Relation,

			Self::Property | Self::Field | Self::Slot => {
				TypeFamily::Enum::Property
			},

			Self::Function => TypeFamily::Enum::Function,

			Self::Constraint => TypeFamily::Enum::Constraint,

			Self::Modality => TypeFamily::Enum::Modality,

			Self::Semantic => TypeFamily::Enum::Semantic,

			Self::Cognitive => TypeFamily::Enum::Cognitive,

			Self::Transformation => TypeFamily::Enum::Transformation,

			Self::Emanation => TypeFamily::Enum::Emanation,

			Self::Severance => TypeFamily::Enum::Severance,
		}
	}

	/// Canonical meta-type of this category.
	pub const fn MetaType(self) -> MetaType::Enum { self.Family().MetaType() }

	/// Whether this category is in the Structure family (Container role).
	pub const fn Is_Structure(self) -> bool {
		matches!(self.Family(), TypeFamily::Enum::Structure)
	}

	/// Whether this category is in the Information family (Notice role).
	pub const fn Is_Information(self) -> bool {
		matches!(self.Family(), TypeFamily::Enum::Information)
	}
}
