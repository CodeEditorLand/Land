//! # Carrier::Mirror::Ontology::Relations: mirror rows for Interface/Ontology/Relations.ts
//!
//! ## Contract
//!
//! - `Module()` returns the typed mirror row for
//!   `Element/Common/TypeScript/Interface/Ontology/Relations.ts`.
//! - `TypeRelationInverse`, `TypeHierarchyRelations` and
//!   `TypeContainmentRelations` read `Carrier::Ontology::Relations::TypeRelation`
//!   `Inverse`/`Is_Type_Hierarchy`/`Is_Containment` over the closed
//!   `Carrier::RelationKind::ALL` family.
//!
//! ## Limits
//!
//! - Rows only; no emission or file I/O.

/// The `Interface/Ontology/Relations.ts` mirror row.
pub fn Module() -> Model::Module {
	Model::Module {
		Path: "Element/Common/TypeScript/Interface/Ontology/Relations.ts",
		Header: r#"/**
 * # Common/TypeScript/Interface/Ontology/Relations: TypeRelation markers, typed relation rows and TypeLink<R>.
 *
 * @module Interface/Ontology/Relations
 *
 * ## Contract
 *
 * - Mirrors Rust Carrier::Ontology::Relations: TypeRelation is the canonical
 *   closed RelationMarker family (one closed relation family, no parallel
 *   taxonomy); TypeLink<R> = Link<R>; TypeEdge<R> = Link<R>; TypeLinkRow is
 *   LinkFields.
 * - TypeRelationRow is the typed descriptor-relation row { Source, Target,
 *   Relation, Label, Role, Cardinality, Required }; no stringly map.
 */"#,
		Imports: vec![
			Model::Import {
				Names: vec![
					Value_Import("RelationMarker"),
					Type_Import("Link"),
					Type_Import("LinkFields"),
					Type_Import_As("RelationMarker", "RelationMarkerType"),
				],
				From: "../Container.js",
				Type_Only: false,
			},
			Model::Import { Names: vec![Type_Import("TypeRole")], From: "./Classification.js", Type_Only: true },
			Model::Import { Names: vec![Type_Import("TypeID")], From: "./Identity.js", Type_Only: true },
		],
		Declarations: vec![
			Declare_Alias("TypeRelation", "/** Canonical type relation family alias of RelationMarker (single owner). */", vec![], Named("RelationMarkerType")),
			Declare_Const("TypeRelation", "/** Canonical TypeRelation labels (same closed family as RelationMarker). */", "RelationMarker"),
			Declare_Record_Map(
				"TypeRelationInverse",
				"/** Inverse of a type relation when one exists. */",
				"TypeRelation",
				Map_Wrapper::Partial,
				Named("TypeRelation"),
				Inverse,
			),
			Declare_Label_Set(
				"TypeHierarchyRelations",
				"/** Whether one relation is a type-hierarchy relation. */",
				"TypeRelation",
				Hierarchy,
			),
			Declare_Label_Set(
				"TypeContainmentRelations",
				"/** Whether one relation is a containment relation. */",
				"TypeRelation",
				Containment,
			),
			Declare_Interface(
				"TypeRelationRow",
				"/** Typed descriptor-relation row: one outgoing relation of a TypeDescriptor. */",
				vec![],
				vec![],
				vec![
					Bare_Property("Source", Named("TypeID")),
					Bare_Property("Target", Named("TypeID")),
					Bare_Property("Relation", Named("TypeRelation")),
					Bare_Property("Label", Named("string")),
					Bare_Property("Role", Named("TypeRole")),
					Bare_Property("Cardinality", Named("number")),
					Bare_Property("Required", Named("boolean")),
				],
			),
			Declare_Alias(
				"TypeLink",
				"/** Canonical typed type-relation link: TypeLink<R> = Link<R>. */",
				vec![Param("R", Some(Named("TypeRelation")), Some(Named("TypeRelation")))],
				Generic("Link", vec![Named("R")]),
			),
			Declare_Alias(
				"TypeEdge",
				"/** Canonical alias: TypeEdge<R> is TypeLink<R>. */",
				vec![Param("R", Some(Named("TypeRelation")), Some(Named("TypeRelation")))],
				Generic("TypeLink", vec![Named("R")]),
			),
			Declare_Alias("TypeLinkRow", "/** Canonical link row body alias (LinkFields). */", vec![], Named("LinkFields")),
		],
	}
}

/// Inverse relation map from the owner `Inverse` function.
fn Inverse() -> Vec<(&'static str, Map_Value)> {
	crate::RelationKind::ALL
		.iter()
		.filter_map(|Each| {
			crate::Ontology::Relations::TypeRelation::Inverse(*Each)
				.map(|Target| (Each.As_Str(), Map_Value::Text(Target.As_Str())))
		})
		.collect()
}

/// Type-hierarchy relations from the owner predicate.
fn Hierarchy() -> Vec<&'static str> {
	crate::RelationKind::ALL
		.iter()
		.filter(|Each| {
			crate::Ontology::Relations::TypeRelation::Is_Type_Hierarchy(**Each)
		})
		.map(|Each| Each.As_Str())
		.collect()
}

/// Containment relations from the owner predicate.
fn Containment() -> Vec<&'static str> {
	crate::RelationKind::ALL
		.iter()
		.filter(|Each| {
			crate::Ontology::Relations::TypeRelation::Is_Containment(**Each)
		})
		.map(|Each| Each.As_Str())
		.collect()
}

use crate::Mirror::Model::{self, Bare_Property, Declare_Alias, Declare_Const, Declare_Interface, Declare_Label_Set, Declare_Record_Map, Generic, Map_Value, Map_Wrapper, Named, Param, Type_Import, Type_Import_As, Value_Import};
