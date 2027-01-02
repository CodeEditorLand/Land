//! # Carrier::Mirror::Ontology::Instances: mirror rows for Interface/Ontology/Instances.ts
//!
//! ## Contract
//!
//! - `Module()` returns the typed mirror row for
//!   `Element/Common/TypeScript/Interface/Ontology/Instances.ts`.
//!
//! ## Limits
//!
//! - Rows only; no emission or file I/O.

/// The `Interface/Ontology/Instances.ts` mirror row.
pub fn Module() -> Model::Module {
	Model::Module {
		Path: "Element/Common/TypeScript/Interface/Ontology/Instances.ts",
		Header: r#"/**
 * # Common/TypeScript/Interface/Ontology/Instances: TypeSchema and TypeInstance aliases.
 *
 * @module Interface/Ontology/Instances
 *
 * ## Contract
 *
 * - Mirrors Rust Carrier::Ontology::Instances: TypeSchema is the canonical Kind
 *   schema (typed slots + Name + Validate hook); TypeSchemaRow is the schema
 *   carrier payload { Name, Columns, Shape, Version }.
 * - TypeInstance<Subject extends TypeSchema = TypeDescriptorKind> is a
 *   Container<Subject> row instance of that schema; TypeInstanceID is TypeID.
 * - No parallel instance type exists: every instance is a Container<Subject> row.
 */"#,
		Imports: vec![
			Model::Import { Names: vec![Type_Import("Container"), Type_Import("Kind")], From: "../Container.js", Type_Only: true },
			Model::Import { Names: vec![Type_Import("TypeDescriptorKind")], From: "./Descriptor.js", Type_Only: true },
			Model::Import { Names: vec![Type_Import("TypeID")], From: "./Identity.js", Type_Only: true },
		],
		Declarations: vec![
			Declare_Alias("TypeSchema", "/** Canonical type schema: the Kind interface (typed slots + Name + Validate hook). */", vec![], Named("Kind")),
			Declare_Interface(
				"TypeSchemaRow",
				"/** Canonical schema carrier payload row. */",
				vec![],
				vec![],
				vec![
					Bare_Property("Name", Named("string")),
					Bare_Property("Columns", Readonly_Array(Named("string"))),
					Bare_Property("Shape", Named("string")),
					Bare_Property("Version", Named("string")),
				],
			),
			Declare_Alias(
				"TypeInstance",
				"/** Canonical typed instance of one schema: a Container<Subject> row. */",
				vec![Param("Subject", Some(Named("TypeSchema")), Some(Named("TypeDescriptorKind")))],
				Generic("Container", vec![Named("Subject")]),
			),
			Declare_Alias("TypeInstanceID", "/** Canonical instance identity: the TypeID identity space. */", vec![], Named("TypeID")),
		],
	}
}

use crate::Mirror::Model::{self, Bare_Property, Declare_Alias, Declare_Interface, Generic, Named, Param, Readonly_Array, Type_Import};
