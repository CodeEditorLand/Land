//! # Carrier::Mirror::Container::Link: mirror rows for Interface/Container/Link.ts
//!
//! ## Contract
//!
//! - `Module()` returns the typed mirror row for
//!   `Element/Common/TypeScript/Interface/Container/Link.ts`.
//!
//! ## Limits
//!
//! - Rows only; no emission or file I/O.

/// The `Interface/Container/Link.ts` mirror row.
pub fn Module() -> Model::Module {
	Model::Module {
		Path: "Element/Common/TypeScript/Interface/Container/Link.ts",
		Header: r#"/**
 * # Common/TypeScript/Interface/Container/Link: typed relations are Containers.
 *
 * @module Interface/Container/Link
 *
 * ## Contract
 *
 * - Link<R> = Container<RelationSubject<R>>; Edge<R> = Link<R>.
 * - RelationKind is the closed relation enum (RelationMarker); RelationSubject<R>
 *   is the generic link Kind marker (mirrors Rust Carrier::RelationSubject<R>).
 * - Links are themselves Containers/Entities with status/provenance/facets/
 *   channel; realized links must resolve to existing NoticeID/EntityID and
 *   never carry a null target (L7).
 *
 * ## Limits
 *
 * - Type declarations only; CreateLink and graph resolution live in Function/Container.ts.
 */"#,
		Imports: vec![
			Model::Import { Names: vec![Type_Import("Container")], From: "./Container.js", Type_Only: true },
			Model::Import { Names: vec![Type_Import("Kind"), Type_Import("LinkFields"), Type_Import("NoFacets"), Type_Import("RelationMarker")], From: "./Kind.js", Type_Only: true },
		],
		Declarations: vec![
			Model::Declaration::Export_Types { Names: vec!["LinkFields", "RelationMarker"], From: None },
			Declare_Alias(
				"RelationKind",
				"/** Closed relation enum alias of RelationMarker (mirrors Rust RelationKind::Enum). */",
				vec![],
				Named("RelationMarker"),
			),
			Declare_Interface(
				"RelationSubject",
				"/** Kind marker of one typed relation row; the marker R is carried in the phantom Relation slot. */",
				vec![Param("R", Some(Named("RelationMarker")), Some(Named("RelationMarker")))],
				vec!["Kind"],
				vec![
					Bare_Property("Body", Named("LinkFields")),
					Bare_Property("Name", Literal("Relation")),
					Bare_Property("Facets", Named("NoFacets")),
					Bare_Property("Relation", Named("R")),
				],
			),
			Declare_Alias(
				"Link",
				"/** Typed relation join: Link<R> is the Container row for relation marker R. */",
				vec![Param("R", Some(Named("RelationMarker")), Some(Named("RelationMarker")))],
				Generic("Container", vec![Generic("RelationSubject", vec![Named("R")])]),
			),
			Declare_Alias(
				"Edge",
				"/** Edge alias of Link. */",
				vec![Param("R", Some(Named("RelationMarker")), Some(Named("RelationMarker")))],
				Generic("Link", vec![Named("R")]),
			),
			Declare_Alias("ContainsLink", "/** Contains relation link. */", vec![], Generic("Link", vec![Literal("Contains")])),
			Declare_Alias("PartOfLink", "/** PartOf relation link. */", vec![], Generic("Link", vec![Literal("PartOf")])),
		],
	}
}

use crate::Mirror::Model::{self, Bare_Property, Declare_Alias, Declare_Interface, Generic, Literal, Named, Param, Type_Import};
