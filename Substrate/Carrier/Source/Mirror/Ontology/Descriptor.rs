//! # Carrier::Mirror::Ontology::Descriptor: mirror rows for Interface/Ontology/Descriptor.ts
//!
//! ## Contract
//!
//! - `Module()` returns the typed mirror row for
//!   `Element/Common/TypeScript/Interface/Ontology/Descriptor.ts`.
//! - `Slot` labels come from `Carrier::Ontology::Descriptor::Slot::ALL`.
//!
//! ## Limits
//!
//! - Rows only; no emission or file I/O.

/// The `Interface/Ontology/Descriptor.ts` mirror row.
pub fn Module() -> Model::Module {
	Model::Module {
		Path: "Element/Common/TypeScript/Interface/Ontology/Descriptor.ts",
		Header: r#"/**
 * # Common/TypeScript/Interface/Ontology/Descriptor: TypeDescriptor row and typed field/slot descriptors.
 *
 * @module Interface/Ontology/Descriptor
 *
 * ## Contract
 *
 * - Mirrors Rust Carrier::Ontology::Descriptor: TypeDescriptor =
 *   Container<TypeDescriptorKind> is the universal Container row viewed as a
 *   type descriptor: TypeID is the NoticeID/EntityID identity, Name the
 *   canonical name, Family/Category/MetaType the closed classification,
 *   Roles/Capabilities the multi-valued profile, Parents the typed parent
 *   identities (no inheritance tree), Aliases canonical aliases, Fields/Slots
 *   typed field and slot descriptors, Relations typed TypeRelationRow rows,
 *   Module/Source provenance labels; typed Facets live on the Container Facets
 *   slot (never a stringly Record<string, string>).
 * - TypeField is one typed field { Name, Type, Role, Required,
 *   Cardinality, Facet }; SlotDescriptor is one typed slot { Slot, Type,
 *   Required, Cardinality, Facet } where Slot is the closed core slot family.
 * - TypeDescriptorKind is the Kind schema; no separate descriptor root exists.
 */"#,
		Imports: vec![
			Model::Import { Names: vec![Type_Import("Container"), Type_Import("Facets"), Type_Import("Kind"), Type_Import("NoticeFacet")], From: "../Container.js", Type_Only: true },
			Model::Import { Names: vec![Type_Import("Capability")], From: "./Capabilities.js", Type_Only: true },
			Model::Import { Names: vec![Type_Import("MetaType"), Type_Import("TypeCategory"), Type_Import("TypeFamily"), Type_Import("TypeRole")], From: "./Classification.js", Type_Only: true },
			Model::Import { Names: vec![Type_Import("TypeID")], From: "./Identity.js", Type_Only: true },
			Model::Import { Names: vec![Type_Import("TypeRelationRow")], From: "./Relations.js", Type_Only: true },
		],
		Declarations: vec![
			Declare_Family(
				"Slot",
				"/** Closed core slot family: the type-level positions a Kind binds and a Container carries. */",
				"/** Closed Slot labels in stable order. */",
				Labels,
				Family_Style::Typed_Object,
			),
			Declare_Interface(
				"TypeField",
				"/** One typed field of a TypeDescriptor. */",
				vec![],
				vec![],
				vec![
					Bare_Property("Name", Named("string")),
					Bare_Property("Type", Named("TypeID")),
					Bare_Property("Role", Named("TypeRole")),
					Bare_Property("Required", Named("boolean")),
					Bare_Property("Cardinality", Named("number")),
					Bare_Property("Facet", Named("NoticeFacet")),
				],
			),
			Declare_Interface(
				"SlotDescriptor",
				"/** One typed slot descriptor: a closed core slot bound to a referenced type. */",
				vec![],
				vec![],
				vec![
					Bare_Property("Slot", Named("Slot")),
					Bare_Property("Type", Named("TypeID")),
					Bare_Property("Required", Named("boolean")),
					Bare_Property("Cardinality", Named("number")),
					Bare_Property("Facet", Named("NoticeFacet")),
				],
			),
			Declare_Interface(
				"TypeDescriptorRow",
				"/** Typed body row of one TypeDescriptor Container. */",
				vec![],
				vec![],
				vec![
					Bare_Property("TypeID", Named("TypeID")),
					Bare_Property("Name", Named("string")),
					Bare_Property("Family", Named("TypeFamily")),
					Bare_Property("Category", Named("TypeCategory")),
					Bare_Property("MetaType", Named("MetaType")),
					Bare_Property("Roles", Readonly_Array(Named("TypeRole"))),
					Bare_Property("Capabilities", Readonly_Array(Named("Capability"))),
					Bare_Property("Parents", Readonly_Array(Named("TypeID"))),
					Bare_Property("Aliases", Readonly_Array(Named("string"))),
					Bare_Property("Fields", Readonly_Array(Named("TypeField"))),
					Bare_Property("Slots", Readonly_Array(Named("SlotDescriptor"))),
					Bare_Property("Relations", Readonly_Array(Named("TypeRelationRow"))),
					Bare_Property("Module", Named("string")),
					Bare_Property("Source", Named("string")),
				],
			),
			Declare_Interface(
				"TypeDescriptorKind",
				"/** Kind schema of one TypeDescriptor Container row. */",
				vec![],
				vec!["Kind"],
				vec![
					Bare_Property("Body", Named("TypeDescriptorRow")),
					Bare_Property("Name", Literal("TypeDescriptor")),
					Bare_Property("Facets", Named("Facets")),
				],
			),
			Declare_Alias("TypeDescriptor", "/** Canonical TypeDescriptor Container row; TypeID is the row NoticeID. */", vec![], Generic("Container", vec![Named("TypeDescriptorKind")])),
		],
	}
}

/// Closed core slot labels from the owner enum in declared order.
fn Labels() -> Vec<&'static str> {
	crate::Ontology::Descriptor::Slot::ALL.iter().map(|Each| Each.As_Str()).collect()
}

use crate::Mirror::Model::{self, Bare_Property, Declare_Alias, Declare_Family, Declare_Interface, Family_Style, Generic, Literal, Named, Readonly_Array, Type_Import};
