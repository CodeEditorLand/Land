//! # Carrier::Test::Ontology: Canonical Type Ontology behavior contracts
//!
//! ## Contract
//!
//! - Classification is a closed metadata/facet layer inside the
//!   Container/Carrier algebra:
//!   TypeFamily/TypeCategory/MetaType/TypeRole/Capability/Slot labels
//!   round-trip, unknown labels refuse, and category/meta-type must belong to
//!   the declared family.
//! - `TypeDescriptor = Container<TypeDescriptorKind>` is one universal row with
//!   TypeID = NoticeID, typed fields/slots/relations/facets, multiple roles and
//!   capabilities, and no inheritance tree; validation refuses empty
//!   identity/name/roles/capabilities, self-parents, duplicate parents/fields/
//!   slots, mismatched relation sources, empty targets and self containment.
//! - `TypeRegistry = Container<TypeRegistryKind>` is one keyed view over
//!   descriptors: registration replaces by TypeID (one owner), parent and
//!   relation targets must resolve, and hierarchy/containment edges must be
//!   acyclic (L4).
//! - `TypeGraph = Container<TypeGraphKind>` is the Notice/Link graph: unique
//!   descriptor nodes, resolved relation endpoints and acyclic containment/
//!   hierarchy edges; Outgoing/Incoming index edges by TypeID.
//! - `UniversalType = Container<UniversalTypeKind>` is a typed metadata view
//!   requiring a descriptor, roles and capabilities; Container/Notice
//!   capability profiles validate their role/capability pairs.
//! - `TypeRelation` is the canonical closed relation family re-exported with
//!   its markers; `TypeLink<R> = Link<R>` fixes the relation by marker.
//!
//! ## Limits
//!
//! - Pure metadata/classification algebra; no I/O, persistence, generation or
//!   migration manifest (owned by task-42).

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

#[path = "Ontology/Classification_Families_Round_Trip_And_Validate.rs"]
mod Classification_Families_Round_Trip_And_Validate;

#[path = "Ontology/Descriptor_Builds_And_Refuses_Invalid_Rows.rs"]
mod Descriptor_Builds_And_Refuses_Invalid_Rows;

#[path = "Ontology/Registry_Resolves_And_Rejects_Cycles.rs"]
mod Registry_Resolves_And_Rejects_Cycles;

#[path = "Ontology/Graph_Unique_Nodes_Resolved_Edges_And_Acyclic.rs"]
mod Graph_Unique_Nodes_Resolved_Edges_And_Acyclic;

#[path = "Ontology/UniversalType_And_Profiles_Require_Classification.rs"]
mod UniversalType_And_Profiles_Require_Classification;

#[path = "Ontology/Relations_Markers_And_Link_Rows.rs"]
mod Relations_Markers_And_Link_Rows;
