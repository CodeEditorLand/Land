//! # Carrier::Mirror::Container::Atom: mirror rows for Interface/Container/Atom.ts
//!
//! ## Contract
//!
//! - `Module()` returns the typed mirror row for
//!   `Element/Common/TypeScript/Interface/Container/Atom.ts`.
//! - `AtomKind` is the TS-facing primitive atom label family; the labels are
//!   authored here once because `Carrier::Atom` also carries internal
//!   `Value`/`Literal`/`Data` carriers that are not TypeScript atom labels.
//!
//! ## Limits
//!
//! - Rows only; no emission or file I/O.

/// The `Interface/Container/Atom.ts` mirror row.
pub fn Module() -> Model::Module {
	Model::Module {
		Path: "Element/Common/TypeScript/Interface/Container/Atom.ts",
		Header: r#"/**
 * # Common/TypeScript/Interface/Container/Atom: minimal Entity/Container with no required child Containers.
 *
 * @module Interface/Container/Atom
 *
 * ## Contract
 *
 * - Primitive value atoms (Null, Bool, Number, Text, Bytes, List, Map) are slot
 *   payload types, not Container rows unless wrapped by a first-party Kind.
 * - Atom is the minimal Entity; it has no required child Containers.
 *
 * ## Limits
 *
 * - Type-only; no runtime wrapper is added for primitive values.
 */"#,
		Imports: vec![],
		Declarations: vec![
			Declare_Alias(
				"AtomValue",
				"/** Primitive atom payload: JSON-compatible value, bytes or bigint. */",
				vec![],
				Union(vec![
					Named("null"),
					Named("boolean"),
					Named("number"),
					Named("string"),
					Named("bigint"),
					Named("Uint8Array"),
					Readonly_Array(Named("AtomValue")),
					Named("{ readonly [Key: string]: AtomValue }"),
				]),
			),
			Declare_Alias(
				"Atom",
				"/** Minimal Entity/Container with no required child Containers. */",
				vec![],
				Named("AtomValue"),
			),
			Declare_Family(
				"AtomKind",
				"/** Closed primitive atom names (no synonym atoms). */",
				"/** Closed AtomKind labels. */",
				Labels,
				Family_Style::As_Const,
			),
		],
	}
}

/// Primitive atom labels in declared order.
fn Labels() -> Vec<&'static str> {
	vec![
		"Null", "Bool", "Number", "Text", "Bytes", "List", "Map", "Tuple",
		"Set", "Option", "Result", "Either",
	]
}

use crate::Mirror::Model::{self, Declare_Alias, Declare_Family, Family_Style, Named, Readonly_Array, Union};
