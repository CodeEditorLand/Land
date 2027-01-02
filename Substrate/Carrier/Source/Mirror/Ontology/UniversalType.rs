//! # Carrier::Mirror::Ontology::UniversalType: mirror rows for Interface/Ontology/UniversalType.ts
//!
//! ## Contract
//!
//! - `Module()` returns the typed mirror row for
//!   `Element/Common/TypeScript/Interface/Ontology/UniversalType.ts`.
//!
//! ## Limits
//!
//! - Rows only; no emission or file I/O.

/// The `Interface/Ontology/UniversalType.ts` mirror row.
pub fn Module() -> Model::Module {
	Model::Module {
		Path: "Element/Common/TypeScript/Interface/Ontology/UniversalType.ts",
		Header: r#"/**
 * # Common/TypeScript/Interface/Ontology/UniversalType: typed metadata view over one type descriptor.
 *
 * @module Interface/Ontology/UniversalType
 *
 * ## Contract
 *
 * - Mirrors Rust Carrier::Ontology::UniversalType: UniversalType =
 *   Container<UniversalTypeKind> is a metadata view holding an optional
 *   TypeDescriptor row plus its typed Roles and Capabilities (multiple
 *   allowed); it is not a parallel root and never re-declares descriptor rows.
 * - Absence law L7: the optional descriptor is TypeDescriptor | undefined;
 *   validation refuses a view without a descriptor, roles or capabilities.
 */"#,
		Imports: vec![
			Model::Import { Names: vec![Type_Import("Container"), Type_Import("Facets"), Type_Import("Kind")], From: "../Container.js", Type_Only: true },
			Model::Import { Names: vec![Type_Import("Capability")], From: "./Capabilities.js", Type_Only: true },
			Model::Import { Names: vec![Type_Import("TypeRole")], From: "./Classification.js", Type_Only: true },
			Model::Import { Names: vec![Type_Import("TypeDescriptor")], From: "./Descriptor.js", Type_Only: true },
		],
		Declarations: vec![
			Declare_Interface(
				"UniversalTypeRow",
				"/** Typed body row of one UniversalType Container. */",
				vec![],
				vec![],
				vec![
					Bare_Property("Descriptor", Union(vec![Named("TypeDescriptor"), Named("undefined")])),
					Bare_Property("Roles", Readonly_Array(Named("TypeRole"))),
					Bare_Property("Capabilities", Readonly_Array(Named("Capability"))),
				],
			),
			Declare_Interface(
				"UniversalTypeKind",
				"/** Kind of the canonical UniversalType metadata view. */",
				vec![],
				vec!["Kind"],
				vec![
					Bare_Property("Body", Named("UniversalTypeRow")),
					Bare_Property("Name", Literal("UniversalType")),
					Bare_Property("Facets", Named("Facets")),
				],
			),
			Declare_Alias("UniversalType", "/** Canonical universal type metadata view: Container<UniversalTypeKind>. */", vec![], Generic("Container", vec![Named("UniversalTypeKind")])),
		],
	}
}

use crate::Mirror::Model::{self, Bare_Property, Declare_Alias, Declare_Interface, Generic, Literal, Named, Readonly_Array, Type_Import, Union};
