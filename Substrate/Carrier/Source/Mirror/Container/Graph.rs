//! # Carrier::Mirror::Container::Graph: mirror rows for Interface/Container/Graph.ts
//!
//! ## Contract
//!
//! - `Module()` returns the typed mirror row for
//!   `Element/Common/TypeScript/Interface/Container/Graph.ts`.
//!
//! ## Limits
//!
//! - Rows only; no emission or file I/O.

/// The `Interface/Container/Graph.ts` mirror row.
pub fn Module() -> Model::Module {
	Model::Module {
		Path: "Element/Common/TypeScript/Interface/Container/Graph.ts",
		Header: r#"/**
 * # Common/TypeScript/Interface/Container/Graph: stratified typed graph view over Containers and Links.
 *
 * @module Interface/Container/Graph
 *
 * ## Contract
 *
 * - Graph = (Set<ContainerRef>, Set<LinkRef>, acyclic Contains/PartOf, indexed
 *   views); Members/Children is derived from Contains/PartOf links (L9 single
 *   graph source) and closure/impact/coverage are derived.
 * - Links resolve to existing EntityID (L2/L7); no parallel child-list model.
 *
 * ## Limits
 *
 * - Type-only; CreateContainerGraph lives in Function/Container.ts.
 */"#,
		Imports: vec![
			Model::Import { Names: vec![Type_Import("Entity")], From: "./Entity.js", Type_Only: true },
			Model::Import { Names: vec![Type_Import("RelationMarker")], From: "./Kind.js", Type_Only: true },
			Model::Import { Names: vec![Type_Import("Link")], From: "./Link.js", Type_Only: true },
		],
		Declarations: vec![Declare_Interface(
			"ContainerGraph",
			"/** Stratified typed graph over Entities and Links. */",
			vec![],
			vec![],
			vec![
				Property("Entities", "/** Entities keyed by NoticeID/EntityID. */", Generic("ReadonlyMap", vec![Named("string"), Named("Entity")])),
				Property("Links", "/** Links keyed by NoticeID. */", Generic("ReadonlyMap", vec![Named("string"), Named("Link")])),
				Method("Resolve", "/** Resolve one entity by identity. */", vec![("ContainerID", Named("string"))], Union(vec![Named("Entity"), Named("undefined")])),
				Method("Members", "/** Members view derived from Contains/PartOf Links. */", vec![("ContainerID", Named("string"))], Readonly_Array(Named("Entity"))),
				Method("Children", "/** Children alias of Members (derived, never stored twice). */", vec![("ContainerID", Named("string"))], Readonly_Array(Named("Entity"))),
				Method("Closure", "/** Derived closure over one relation marker. */", vec![("Relation", Named("RelationMarker")), ("ContainerID", Named("string"))], Readonly_Array(Named("Entity"))),
			],
		)],
	}
}

use crate::Mirror::Model::{self, Declare_Interface, Generic, Method, Named, Property, Readonly_Array, Type_Import, Union};
