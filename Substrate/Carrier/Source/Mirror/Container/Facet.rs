//! # Carrier::Mirror::Container::Facet: mirror rows for Interface/Container/Facet.ts
//!
//! ## Contract
//!
//! - `Module()` returns the typed mirror row for
//!   `Element/Common/TypeScript/Interface/Container/Facet.ts`.
//! - `NoticeFacet` labels and `NoticeFacetFieldNames` entries read
//!   `Carrier::NoticeFacet::ALL`/`As_Str`/`Fields` at generation time.
//!
//! ## Limits
//!
//! - Rows only; no emission or file I/O.

/// The `Interface/Container/Facet.ts` mirror row.
pub fn Module() -> Model::Module {
	Model::Module {
		Path: "Element/Common/TypeScript/Interface/Container/Facet.ts",
		Header: r#"/**
 * # Common/TypeScript/Interface/Container/Facet: one canonical facet model.
 *
 * @module Interface/Container/Facet
 *
 * ## Contract
 *
 * - Facet = Container<FacetKind>; canonical FacetRow carries ID, Facet
 *   (closed NoticeFacet enum), Subject, Name, Value, Source, Provenance, Weight.
 * - Facets is a typed collection keyed by the closed NoticeFacet enum (25
 *   facet catalog); no parallel FacetDescriptor or facet table exists.
 *
 * ## Limits
 *
 * - Type declarations only; CreateFacet lives in Function/Container.ts.
 */"#,
		Imports: vec![
			Model::Import { Names: vec![Type_Import("Container")], From: "./Container.js", Type_Only: true },
			Model::Import { Names: vec![Type_Import("Kind"), Type_Import("NoFacets")], From: "./Kind.js", Type_Only: true },
			Model::Import { Names: vec![Type_Import("ContainerWeight")], From: "./Measurement.js", Type_Only: true },
		],
		Declarations: vec![
			Declare_Family(
				"NoticeFacet",
				"/** Closed Notice facet catalog (25 facets). */",
				"/** Closed NoticeFacet labels in stable order. */",
				Labels,
				Family_Style::Typed_Object,
			),
			Declare_Interface(
				"FacetRow",
				"/** One canonical typed facet row carried by Facet = Container<FacetKind>. */",
				vec![],
				vec![],
				vec![
					Bare_Property("ID", Named("string")),
					Bare_Property("Facet", Named("NoticeFacet")),
					Bare_Property("Subject", Named("string")),
					Bare_Property("Name", Named("string")),
					Bare_Property("Value", Named("string")),
					Bare_Property("Source", Named("string")),
					Bare_Property("Provenance", Named("string")),
					Bare_Property("Weight", Named("ContainerWeight")),
				],
			),
			Declare_Interface(
				"FacetKind",
				"/** Kind of one canonical facet row. */",
				vec![],
				vec!["Kind"],
				vec![
					Bare_Property("Body", Named("FacetRow")),
					Bare_Property("Name", Literal("Facet")),
					Bare_Property("Facets", Named("NoFacets")),
				],
			),
			Declare_Alias("Facet", "/** Canonical Facet row alias. */", vec![], Generic("Container", vec![Named("FacetKind")])),
			Declare_Interface(
				"Facets",
				"/** Typed facet collection keyed by the closed NoticeFacet family. */",
				vec![],
				vec![],
				vec![Bare_Property("Rows", Generic("ReadonlyMap", vec![Named("NoticeFacet"), Named("Facet")]))],
			),
			Declare_Record_Map(
				"NoticeFacetFieldNames",
				"/** Canonical field-name catalog per facet family (mirrors Rust NoticeFacet::Fields). */",
				"NoticeFacet",
				Map_Wrapper::Readonly,
				Readonly_Array(Named("string")),
				Field_Names,
			),
		],
	}
}

/// Closed facet labels from the owner enum in declared order.
fn Labels() -> Vec<&'static str> {
	crate::NoticeFacet::ALL.iter().map(|Each| Each.As_Str()).collect()
}

/// Facet field names from the owner enum `Fields` function.
fn Field_Names() -> Vec<(&'static str, Map_Value)> {
	crate::NoticeFacet::ALL
		.iter()
		.map(|Each| {
			(
				Each.As_Str(),
				Map_Value::Labels(Each.Fields().iter().map(|Field| *Field).collect()),
			)
		})
		.collect()
}

use crate::Mirror::Model::{self, Bare_Property, Declare_Alias, Declare_Family, Declare_Interface, Declare_Record_Map, Family_Style, Generic, Literal, Map_Value, Map_Wrapper, Named, Readonly_Array, Type_Import};
