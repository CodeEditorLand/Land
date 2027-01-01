//! # Carrier::Ontology::Prelude: core Container/Carrier aliases used by the Ontology layer
//!
//! ## Contract
//!
//! - The Ontology layer is metadata/classification inside the Container/Carrier
//!   algebra; it never defines a parallel row/registry/root.
//! - Every name below is re-exported from the domain-neutral Carrier core
//!   (`crate`), the one owner of
//!   Container/Notice/Kind/Link/Facet/Channel/Relation.
//! - `TypeDescriptor`/`UniversalType` are `Container<...Kind>` rows and
//!   `TypeLink<R>` is `Link<R>`; the imports live here so a core rename is a
//!   one-file change.
//!
//! ## Limits
//!
//! - Re-export file only; no local type definitions.

pub use crate::{
	AbilityFields,
	Channel,
	Container,
	ContainerMeasure,
	ContextFields,
	Edge,
	EntityID,
	Facet,
	Facets,
	Kind,
	LayoutFields,
	Link,
	LinkFields,
	NoFacets,
	Notice,
	NoticeFacet,
	NoticeID,
	NoticeStatus,
	OriginFields,
	Relation,
	RelationKind,
	RelationRow,
	RuleFields,
	SchemaFields,
	ShapeFields,
	StoreFields,
	ViewFields,
	WireFields,
};
