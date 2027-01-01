//! # Carrier::Ontology::Seed: the procedural canonical builtin TypeRegistry seed
//!
//! ## Contract
//!
//! - `Builtin_Descriptors() -> Vec<TypeDescriptor>`: one descriptor for every
//!   closed `TypeCategory` variant, classified by
//!   `Category.Family()`/`Family.MetaType()`, with the canonical
//!   role/capability profile of `Profile_Of(Category)` and the canonical
//!   aliases of `Aliases_Of(Category)` (e.g. `Container` aliases
//!   `Notice`/`Row`/`Item`/`Nest`; `Notice` aliases `Container`; `Link` aliases
//!   `Edge`).
//! - `Builtin_Registry() -> TypeRegistry` / `Builtin_Graph() -> TypeGraph`: the
//!   canonical seed views built through `TypeRegistry::From_Descriptors` and
//!   `TypeRegistry::Graph`; no hand-maintained descriptor table exists.
//! - `Builtin_Descriptors()` also appends the Substrate Kind marker rows from
//!   `KindSeed::Kind_Descriptors()` so every Kind marker resolves in the same
//!   one registry and graph.
//! - `Profile_Of` / `Aliases_Of`: the one classification projection over the
//!   closed category family and the migration classification profile constants.
//!
//! ## Limits
//!
//! - Seed construction only; registry/graph validation lives in `Validation`,
//!   persistence in `Store::Derived` and generated projections in Maintain.

/// The canonical role/capability profile of one closed category.
pub fn Profile_Of(
	Category: TypeCategory::Enum,
) -> (&'static [TypeRole::Enum], &'static [Capability::Enum]) {
	match Category {
		TypeCategory::Enum::Container
		| TypeCategory::Enum::Collection
		| TypeCategory::Enum::Group
		| TypeCategory::Enum::Aggregate
		| TypeCategory::Enum::Composite
		| TypeCategory::Enum::Namespace
		| TypeCategory::Enum::Repository
		| TypeCategory::Enum::Registry
		| TypeCategory::Enum::Environment
		| TypeCategory::Enum::Scope
		| TypeCategory::Enum::Context
		| TypeCategory::Enum::Domain
		| TypeCategory::Enum::Enclosure
		| TypeCategory::Enum::Storage
		| TypeCategory::Enum::Partition
		| TypeCategory::Enum::BoundaryContainer => {
			(Roles_Container, Capabilities_Container)
		},

		TypeCategory::Enum::Notice
		| TypeCategory::Enum::Notification
		| TypeCategory::Enum::Announcement
		| TypeCategory::Enum::Alert
		| TypeCategory::Enum::Warning
		| TypeCategory::Enum::Advisory
		| TypeCategory::Enum::Message
		| TypeCategory::Enum::Bulletin
		| TypeCategory::Enum::Declaration
		| TypeCategory::Enum::Disclosure
		| TypeCategory::Enum::Statement
		| TypeCategory::Enum::Report
		| TypeCategory::Enum::Reminder
		| TypeCategory::Enum::Signal
		| TypeCategory::Enum::InformationNotice
		| TypeCategory::Enum::SystemNotice
		| TypeCategory::Enum::StatusNotice
		| TypeCategory::Enum::LegalNotice => (Roles_Notice, Capabilities_Notice),

		TypeCategory::Enum::Link => (Roles_Relation, Capabilities_Relation),

		TypeCategory::Enum::Facet
		| TypeCategory::Enum::Placeholder
		| TypeCategory::Enum::Atom
		| TypeCategory::Enum::Field
		| TypeCategory::Enum::Slot
		| TypeCategory::Enum::Schema
		| TypeCategory::Enum::Instance
		| TypeCategory::Enum::Graph
		| TypeCategory::Enum::Universal => (Roles_Structure, Capabilities_Structure),

		TypeCategory::Enum::Channel => (Roles_Channel, Capabilities_Channel),

		TypeCategory::Enum::System
		| TypeCategory::Enum::SystemDescriptor
		| TypeCategory::Enum::Realization
		| TypeCategory::Enum::Projection
		| TypeCategory::Enum::FixedPoint => (Roles_Process, Capabilities_Process),

		TypeCategory::Enum::Certificate
		| TypeCategory::Enum::Evidence
		| TypeCategory::Enum::Equivalence
		| TypeCategory::Enum::Parity
		| TypeCategory::Enum::Conformance => {
			(Roles_Constraint, Capabilities_Constraint)
		},

		Other => {
			match Other.Family() {
				TypeFamily::Enum::Structure => {
					(Roles_Structure, Capabilities_Structure)
				},

				TypeFamily::Enum::Information => {
					(Roles_Notice, Capabilities_Notice)
				},

				TypeFamily::Enum::Entity => (Roles_Entity, Capabilities_Entity),

				TypeFamily::Enum::Process => {
					(Roles_Process, Capabilities_Process)
				},

				TypeFamily::Enum::State => (Roles_State, Capabilities_State),

				TypeFamily::Enum::Event => (Roles_Event, Capabilities_Event),

				TypeFamily::Enum::Relation => {
					(Roles_Relation, Capabilities_Relation)
				},

				TypeFamily::Enum::Property => {
					(Roles_Property, Capabilities_Property)
				},

				TypeFamily::Enum::Function => {
					(Roles_Function, Capabilities_Function)
				},

				TypeFamily::Enum::Constraint => {
					(Roles_Constraint, Capabilities_Constraint)
				},

				TypeFamily::Enum::Modality => {
					(Roles_Modality, Capabilities_Modality)
				},

				TypeFamily::Enum::Semantic => {
					(Roles_Semantic, Capabilities_Semantic)
				},

				TypeFamily::Enum::Cognitive => {
					(Roles_Cognitive, Capabilities_Cognitive)
				},

				TypeFamily::Enum::Transformation => {
					(Roles_Transformation, Capabilities_Transformation)
				},

				TypeFamily::Enum::Emanation => {
					(Roles_Emanation, Capabilities_Emanation)
				},

				TypeFamily::Enum::Severance => {
					(Roles_Severance, Capabilities_Severance)
				},
			}
		},
	}
}

/// The canonical aliases of one closed category.
pub fn Aliases_Of(Category: TypeCategory::Enum) -> &'static [&'static str] {
	match Category {
		TypeCategory::Enum::Container => &["Notice", "Row", "Item", "Nest"],

		TypeCategory::Enum::Notice => &["Container"],

		TypeCategory::Enum::Link => &["Edge"],

		TypeCategory::Enum::Channel => {
			&["NoticeChannelRoute", "NoticeChannelDelivery"]
		},

		TypeCategory::Enum::Placeholder => &["TypedHole"],

		TypeCategory::Enum::Atom => &["Value", "Literal", "Data"],

		TypeCategory::Enum::Schema => &["Kind"],

		TypeCategory::Enum::Instance => &["EntityInstance"],

		TypeCategory::Enum::Universal => &["UniversalType"],

		_ => &[],
	}
}

/// Builds the canonical builtin `TypeDescriptor` rows for every closed
/// category.
pub fn Builtin_Descriptors() -> Vec<TypeDescriptor> {
	let mut Descriptors: Vec<TypeDescriptor> = TypeCategory::Enum::ALL
		.iter()
		.map(|Category| {
			let Name = Category.As_Str();

			let Family = Category.Family();

			let mut Descriptor = TypeDescriptor::New(
				String::from(Name),
				String::from(Name),
				Family,
				*Category,
				Family.MetaType(),
			);

			let (Roles, Capabilities) = Profile_Of(*Category);

			for Role in Roles {
				Descriptor = Descriptor.With_Role(*Role);
			}

			for Capability in Capabilities {
				Descriptor = Descriptor.With_Capability(*Capability);
			}

			for Alias in Aliases_Of(*Category) {
				Descriptor = Descriptor.With_Alias(String::from(*Alias));
			}

			Descriptor
		})
		.collect();

	Descriptors.extend(super::KindSeed::Kind_Descriptors());

	Descriptors
}

/// Builds the canonical builtin `TypeRegistry` seed view.
pub fn Builtin_Registry() -> TypeRegistry {
	TypeRegistry::From_Descriptors(Builtin_Descriptors())
}

/// Builds the canonical builtin `TypeGraph` seed view.
pub fn Builtin_Graph() -> TypeGraph { Builtin_Registry().Graph() }

use super::{
	Capabilities::Capability,
	Classification::{TypeCategory, TypeFamily, TypeRole},
	Descriptor::TypeDescriptor,
	Migration::Classification::{
		Capabilities_Channel,
		Capabilities_Cognitive,
		Capabilities_Constraint,
		Capabilities_Container,
		Capabilities_Emanation,
		Capabilities_Entity,
		Capabilities_Event,
		Capabilities_Function,
		Capabilities_Information,
		Capabilities_Modality,
		Capabilities_Notice,
		Capabilities_Process,
		Capabilities_Property,
		Capabilities_Relation,
		Capabilities_Semantic,
		Capabilities_Severance,
		Capabilities_State,
		Capabilities_Structure,
		Capabilities_Transformation,
		Roles_Channel,
		Roles_Cognitive,
		Roles_Constraint,
		Roles_Container,
		Roles_Emanation,
		Roles_Entity,
		Roles_Event,
		Roles_Function,
		Roles_Information,
		Roles_Modality,
		Roles_Notice,
		Roles_Process,
		Roles_Property,
		Roles_Relation,
		Roles_Semantic,
		Roles_Severance,
		Roles_State,
		Roles_Structure,
		Roles_Transformation,
	},
	Registry::{TypeGraph, TypeRegistry},
};
