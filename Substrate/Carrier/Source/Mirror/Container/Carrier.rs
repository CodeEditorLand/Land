//! # Carrier::Mirror::Container::Carrier: mirror rows for Interface/Container/Carrier.ts
//!
//! ## Contract
//!
//! - `Module()` returns the typed mirror row for
//!   `Element/Common/TypeScript/Interface/Container/Carrier.ts`.
//! - `Sort` labels come from `Carrier::SortKind::ALL` `As_Str` in declared
//!   order; the interface shapes are authored once here.
//!
//! ## Limits
//!
//! - Rows only; no emission or file I/O.

/// The `Interface/Container/Carrier.ts` mirror row.
pub fn Module() -> Model::Module {
	Model::Module {
		Path: "Element/Common/TypeScript/Interface/Container/Carrier.ts",
		Header: r#"/**
 * # Common/TypeScript/Interface/Container/Carrier: typed semantic carrier family and Universe root.
 *
 * @module Interface/Container/Carrier
 *
 * ## Contract
 *
 * - Carrier<S: Sort> is the semantic carrier family: the underlying typed set
 *   for each sort S (Schema, Value, Entity, Ref, Graph, Quantity, Operation,
 *   Effect, Process, Universe).
 * - Carrier<EntitySort> = Entity; Carrier itself is the typed set, not a Container.
 * - Universe = Carrier<UniverseSort> / Container<UniverseKind> root algebra;
 *   holds the carrier family, Graph, Schema, Mechanisms, Connectors,
 *   Projections, Boundaries and Store; excludes itself from its member set.
 * - Term<EntitySort> is syntax: Record(Container) | Rel(Link) |
 *   Decoration(Facet/Channel) | Hole(Placeholder) | Atom(...); interpretation
 *   maps Term to Carrier.
 *
 * ## Limits
 *
 * - Type declarations only; runtime Universe helpers live in Function/Container.ts.
 */"#,
		Imports: vec![
			Model::Import { Names: vec![Type_Import("Atom")], From: "./Atom.js", Type_Only: true },
			Model::Import { Names: vec![Type_Import("Container"), Type_Import("ContainerRef")], From: "./Container.js", Type_Only: true },
			Model::Import { Names: vec![Type_Import("Entity")], From: "./Entity.js", Type_Only: true },
			Model::Import { Names: vec![Type_Import("ContainerGraph")], From: "./Graph.js", Type_Only: true },
			Model::Import { Names: vec![Type_Import("Kind"), Type_Import("NoFacets")], From: "./Kind.js", Type_Only: true },
			Model::Import { Names: vec![Type_Import("ContainerQuantity")], From: "./Measurement.js", Type_Only: true },
		],
		Declarations: vec![
			Declare_Alias(
				"Sort",
				"/** Sort indexes carriers. */",
				vec![],
				Union(Sort_Labels().into_iter().map(|Each| Literal(Each)).collect()),
			),
			Declare_Alias("EntitySort", "/** Entity sort marker. */", vec![], Literal("Entity")),
			Declare_Alias("UniverseSort", "/** Universe sort marker. */", vec![], Literal("Universe")),
			Declare_Interface(
				"UniverseFields",
				"/** Typed body of the Universe root algebra. */",
				vec![],
				vec![],
				vec![
					Bare_Property("CarrierFamily", Readonly_Array(Named("Sort"))),
					Bare_Property("Graph", Named("ContainerGraph")),
					Bare_Property("Schema", Generic("Container", vec![Named("Kind")])),
					Bare_Property("Mechanisms", Readonly_Array(Named("Entity"))),
					Bare_Property("Connectors", Readonly_Array(Named("Entity"))),
					Bare_Property("Projections", Readonly_Array(Named("Entity"))),
					Bare_Property("Boundaries", Readonly_Array(Named("Entity"))),
					Bare_Property("Store", Generic("Container", vec![Named("Kind")])),
					Bare_Property("Members", Readonly_Array(Named("Entity"))),
				],
			),
			Declare_Interface(
				"UniverseKind",
				"/** Kind of the Universe root algebra. */",
				vec![],
				vec!["Kind"],
				vec![
					Bare_Property("Body", Named("UniverseFields")),
					Bare_Property("Name", Literal("Universe")),
					Bare_Property("Facets", Named("NoFacets")),
				],
			),
			Declare_Alias(
				"Universe",
				"/** Universe root algebra: holds the carrier family and excludes itself from Members. */",
				vec![],
				Generic("Container", vec![Named("UniverseKind")]),
			),
			Declare_Interface(
				"CarrierMap",
				"/** Carrier family indexed by Sort. */",
				vec![],
				vec![],
				vec![
					Bare_Property("Schema", Generic("Container", vec![Named("Kind")])),
					Bare_Property("Value", Named("Atom")),
					Bare_Property("Entity", Named("Entity")),
					Bare_Property("Ref", Named("ContainerRef")),
					Bare_Property("Graph", Named("ContainerGraph")),
					Bare_Property("Quantity", Named("ContainerQuantity")),
					Bare_Property("Operation", Named("unknown")),
					Bare_Property("Effect", Named("unknown")),
					Bare_Property("Process", Named("unknown")),
					Bare_Property("Universe", Named("Universe")),
				],
			),
			Declare_Alias(
				"Carrier",
				"/** Typed semantic carrier for one sort. */",
				vec![Param("S", Some(Named("Sort")), None)],
				Named("CarrierMap[S]"),
			),
			Declare_Alias(
				"Term",
				"/** Term syntax: interpretation maps Term to Carrier. */",
				vec![Param("S", Some(Named("Sort")), Some(Literal("Entity")))],
				Union(vec![
					Named("{ readonly Kind: \"Record\"; readonly Container: Container<Kind> }"),
					Named("{ readonly Kind: \"Rel\"; readonly Link: Container<Kind> }"),
					Named("{ readonly Kind: \"Decoration\"; readonly Entity: Entity }"),
					Named("{ readonly Kind: \"Hole\"; readonly Placeholder: Entity }"),
					Named("{ readonly Kind: \"Atom\"; readonly Atom: Atom }"),
					Named("{ readonly Kind: \"Carrier\"; readonly Value: Carrier<S> }"),
				]),
			),
		],
	}
}

/// Closed sort labels from the owner enum in declared order.
fn Sort_Labels() -> Vec<&'static str> {
	crate::SortKind::ALL.iter().map(|Each| Each.As_Str()).collect()
}

use crate::Mirror::Model::{self, Bare_Property, Declare_Alias, Declare_Interface, Generic, Literal, Named, Param, Readonly_Array, Type_Import, Union};
