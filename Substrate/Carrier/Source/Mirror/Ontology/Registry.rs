//! # Carrier::Mirror::Ontology::Registry: mirror rows for Interface/Ontology/Registry.ts
//!
//! ## Contract
//!
//! - `Module()` returns the typed mirror row for
//!   `Element/Common/TypeScript/Interface/Ontology/Registry.ts`.
//!
//! ## Limits
//!
//! - Rows only; no emission or file I/O.

/// The `Interface/Ontology/Registry.ts` mirror row.
pub fn Module() -> Model::Module {
	Model::Module {
		Path: "Element/Common/TypeScript/Interface/Ontology/Registry.ts",
		Header: r#"/**
 * # Common/TypeScript/Interface/Ontology/Registry: TypeRegistry view over descriptors and TypeGraph Notice/Link graph.
 *
 * @module Interface/Ontology/Registry
 *
 * ## Contract
 *
 * - Mirrors Rust Carrier::Ontology::Registry: TypeRegistry =
 *   Container<TypeRegistryKind> is the ONE typed registry view over
 *   TypeDescriptor rows keyed by TypeID (ordered map, no parallel table or
 *   duplicate index); TypeGraph = Container<TypeGraphKind> is the Notice/Link
 *   graph over descriptors with typed Descriptors nodes and Relations edges.
 * - Outgoing/Incoming are derived indexes over Relations (no stored adjacency copy).
 */"#,
		Imports: vec![
			Model::Import { Names: vec![Type_Import("Container"), Type_Import("Kind"), Type_Import("NoFacets")], From: "../Container.js", Type_Only: true },
			Model::Import { Names: vec![Type_Import("TypeDescriptor")], From: "./Descriptor.js", Type_Only: true },
			Model::Import { Names: vec![Type_Import("TypeID")], From: "./Identity.js", Type_Only: true },
			Model::Import { Names: vec![Type_Import("TypeRelationRow")], From: "./Relations.js", Type_Only: true },
		],
		Declarations: vec![
			Declare_Interface(
				"TypeRegistryBody",
				"/** Typed body row of one TypeRegistry Container: descriptors keyed by TypeID. */",
				vec![],
				vec![],
				vec![
					Bare_Property("RegistryID", Named("string")),
					Bare_Property("Name", Named("string")),
					Bare_Property("Descriptors", Generic("ReadonlyMap", vec![Named("TypeID"), Named("TypeDescriptor")])),
				],
			),
			Declare_Interface(
				"TypeRegistryKind",
				"/** Kind of the canonical TypeRegistry view. */",
				vec![],
				vec!["Kind"],
				vec![
					Bare_Property("Body", Named("TypeRegistryBody")),
					Bare_Property("Name", Literal("TypeRegistry")),
					Bare_Property("Facets", Named("NoFacets")),
				],
			),
			Declare_Alias("TypeRegistry", "/** Canonical type registry view: Container<TypeRegistryKind>. */", vec![], Generic("Container", vec![Named("TypeRegistryKind")])),
			Declare_Interface(
				"TypeGraphBody",
				"/** Typed body row of one TypeGraph Container: descriptor nodes and relation edges. */",
				vec![],
				vec![],
				vec![
					Bare_Property("Descriptors", Readonly_Array(Named("TypeDescriptor"))),
					Bare_Property("Relations", Readonly_Array(Named("TypeRelationRow"))),
				],
			),
			Declare_Interface(
				"TypeGraphKind",
				"/** Kind of the canonical TypeGraph Notice/Link graph. */",
				vec![],
				vec!["Kind"],
				vec![
					Bare_Property("Body", Named("TypeGraphBody")),
					Bare_Property("Name", Literal("TypeGraph")),
					Bare_Property("Facets", Named("NoFacets")),
				],
			),
			Declare_Alias("TypeGraph", "/** Canonical type graph: Container<TypeGraphKind>. */", vec![], Generic("Container", vec![Named("TypeGraphKind")])),
		],
	}
}

use crate::Mirror::Model::{self, Bare_Property, Declare_Alias, Declare_Interface, Generic, Literal, Named, Readonly_Array, Type_Import};
