//! # Carrier::Mirror::Container::Placeholder: mirror rows for Interface/Container/Placeholder.ts
//!
//! ## Contract
//!
//! - `Module()` returns the typed mirror row for
//!   `Element/Common/TypeScript/Interface/Container/Placeholder.ts`.
//! - `PlaceholderState` labels come from `Carrier::PlaceholderState::ALL`; the
//!   unresolved subset filters the same owner enum.
//!
//! ## Limits
//!
//! - Rows only; no emission or file I/O.

/// The `Interface/Container/Placeholder.ts` mirror row.
pub fn Module() -> Model::Module {
	Model::Module {
		Path: "Element/Common/TypeScript/Interface/Container/Placeholder.ts",
		Header: r#"/**
 * # Common/TypeScript/Interface/Container/Placeholder: typed hole for an expected unresolved Entity.
 *
 * @module Interface/Container/Placeholder
 *
 * ## Contract
 *
 * - Placeholder = Container<PlaceholderKind>; PlaceholderFields carries Slot,
 *   Expected, ExpectedContainer, State (PlaceholderState), Resolution, Fallback,
 *   Required, Cardinality, Constraints, Origin, Provenance.
 * - States: Reserved, Planned, Missing, Stub, Unresolved, Deferred,
 *   FallbackOnly, Resolved. A Placeholder is countable as 1 C and is not a Link;
 *   gates count unresolved placeholders as Missing/Stub.
 * - Absence law L7: Option<Value> for optional value fields; Placeholder for an
 *   expected unresolved Entity; Status Missing/Stub for existing rows; Links
 *   resolve to existing EntityID with no null target.
 *
 * ## Limits
 *
 * - Type declarations only; CreatePlaceholder lives in Function/Container.ts.
 */"#,
		Imports: vec![
			Model::Import { Names: vec![Type_Import("Container")], From: "./Container.js", Type_Only: true },
			Model::Import { Names: vec![Type_Import("Kind"), Type_Import("NoFacets")], From: "./Kind.js", Type_Only: true },
		],
		Declarations: vec![
			Declare_Family(
				"PlaceholderState",
				"/** Closed placeholder lifecycle state. */",
				"/** Closed PlaceholderState labels in stable order. */",
				Labels,
				Family_Style::Typed_Object,
			),
			Declare_Interface(
				"PlaceholderFields",
				"/** Typed Placeholder row fields. */",
				vec![],
				vec![],
				vec![
					Bare_Property("Slot", Named("string")),
					Bare_Property("Expected", Named("string")),
					Bare_Property("ExpectedContainer", Named("string")),
					Bare_Property("State", Named("PlaceholderState")),
					Bare_Property("Resolution", Named("string")),
					Bare_Property("Fallback", Named("string")),
					Bare_Property("Required", Named("boolean")),
					Bare_Property("Cardinality", Named("string")),
					Bare_Property("Constraints", Readonly_Array(Named("string"))),
					Bare_Property("Origin", Named("string")),
					Bare_Property("Provenance", Named("string")),
				],
			),
			Declare_Interface(
				"PlaceholderKind",
				"/** Kind of one Placeholder row. */",
				vec![],
				vec!["Kind"],
				vec![
					Bare_Property("Body", Named("PlaceholderFields")),
					Bare_Property("Name", Literal("Placeholder")),
					Bare_Property("Facets", Named("NoFacets")),
				],
			),
			Declare_Alias(
				"Placeholder",
				"/** Typed hole for an expected unresolved Entity; countable as 1 C. */",
				vec![
					Param("ExpectedContainer", Some(Named("Kind")), Some(Named("Kind"))),
					Param("ExpectedNotice", Some(Named("Kind")), Some(Named("Kind"))),
				],
				Named("Container<PlaceholderKind> & { readonly ExpectedContainerKind?: ExpectedContainer; readonly ExpectedNoticeKind?: ExpectedNotice; }"),
			),
			Declare_Label_Set(
				"UnresolvedPlaceholderStates",
				"/** Unresolved placeholder states counted as Missing/Stub by gates. */",
				"PlaceholderState",
				Unresolved,
			),
		],
	}
}

/// Closed placeholder-state labels from the owner enum in declared order.
fn Labels() -> Vec<&'static str> {
	crate::PlaceholderState::ALL.iter().map(|Each| Each.As_Str()).collect()
}

/// Unresolved placeholder states in owner declared order.
fn Unresolved() -> Vec<&'static str> {
	crate::PlaceholderState::ALL
		.iter()
		.map(|Each| *Each)
		.filter(|Each| {
			matches!(
				*Each,
				crate::PlaceholderState::Enum::Missing
					| crate::PlaceholderState::Enum::Stub
					| crate::PlaceholderState::Enum::Unresolved
			)
		})
		.map(|Each| Each.As_Str())
		.collect()
}

use crate::Mirror::Model::{self, Bare_Property, Declare_Alias, Declare_Family, Declare_Interface, Declare_Label_Set, Family_Style, Literal, Named, Param, Readonly_Array, Type_Import};
