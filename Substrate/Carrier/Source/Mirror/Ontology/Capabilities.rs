//! # Carrier::Mirror::Ontology::Capabilities: mirror rows for Interface/Ontology/Capabilities.ts
//!
//! ## Contract
//!
//! - `Module()` returns the typed mirror row for
//!   `Element/Common/TypeScript/Interface/Ontology/Capabilities.ts`.
//! - `Capability` labels, `CapabilityRole`, communication/structure subsets and
//!   the Container/Notice role and capability constants read
//!   `Carrier::Ontology::Capabilities` owner enum/functions at generation time.
//!
//! ## Limits
//!
//! - Rows only; no emission or file I/O.

/// The `Interface/Ontology/Capabilities.ts` mirror row.
pub fn Module() -> Model::Module {
	Model::Module {
		Path: "Element/Common/TypeScript/Interface/Ontology/Capabilities.ts",
		Header: r#"/**
 * # Common/TypeScript/Interface/Ontology/Capabilities: closed Capability family and typed role/capability profiles.
 *
 * @module Interface/Ontology/Capabilities
 *
 * ## Contract
 *
 * - Mirrors Rust Carrier::Ontology::Capabilities: Capability is closed
 *   (Contain, Store, Organize, Notify, Announce, Transform, Separate, Generate,
 *   Observe, Reference); each capability maps to a canonical TypeRole and
 *   communication/structure capabilities are marked.
 * - CapabilityProfile is a typed { Roles, Capabilities } pair; descriptors and
 *   UniversalType carry multiple roles/capabilities (no inheritance tree, no
 *   stringly bag).
 * - Container is the Structure-family role (Container role: Contain/Store/
 *   Organize/Separate); Notice is the Information-family role (Subject/
 *   Communicator/Contained roles: Notify/Announce/Reference/Observe).
 */"#,
		Imports: vec![
			Model::Import { Names: vec![Type_Import("TypeRole")], From: "./Classification.js", Type_Only: true },
		],
		Declarations: vec![
			Declare_Family(
				"Capability",
				"/** Closed capability family: what a type can do in the Container/Notice algebra. */",
				"/** Closed Capability labels in stable order. */",
				Labels,
				Family_Style::Typed_Object,
			),
			Declare_Record_Map(
				"CapabilityRole",
				"/** Canonical role of one capability. */",
				"Capability",
				Map_Wrapper::Readonly,
				Named("TypeRole"),
				Roles,
			),
			Declare_Label_Set(
				"CommunicationCapabilities",
				"/** Whether one capability is a communication capability (Notify/Announce). */",
				"Capability",
				Communication,
			),
			Declare_Label_Set(
				"StructureCapabilities",
				"/** Whether one capability is a structure capability (Contain/Store/Organize/Separate). */",
				"Capability",
				Structure,
			),
			Declare_Interface(
				"CapabilityProfile",
				"/** Typed role/capability profile carried by descriptors and UniversalType. */",
				vec![],
				vec![],
				vec![
					Bare_Property("Roles", Readonly_Array(Named("TypeRole"))),
					Bare_Property("Capabilities", Readonly_Array(Named("Capability"))),
				],
			),
			Declare_Label_Set(
				"ContainerRoles",
				"/** Container = Structure-family role: Container role with structure capabilities. */",
				"TypeRole",
				Container_Roles,
			),
			Declare_Label_Set(
				"ContainerCapabilities",
				"/** Container = Structure-family capabilities. */",
				"Capability",
				Container_Capabilities,
			),
			Declare_Label_Set(
				"NoticeRoles",
				"/** Notice = Information-family role: Subject/Communicator/Contained roles. */",
				"TypeRole",
				Notice_Roles,
			),
			Declare_Label_Set(
				"NoticeCapabilities",
				"/** Notice = Information-family capabilities. */",
				"Capability",
				Notice_Capabilities,
			),
			Declare_Arrow(
				"ContainerProfile",
				"/** Builds the canonical Container profile (Structure family role). */",
				Named("CapabilityProfile"),
				vec![
					("Capabilities", "ContainerCapabilities"),
					("Roles", "ContainerRoles"),
				],
			),
			Declare_Arrow(
				"NoticeProfile",
				"/** Builds the canonical Notice profile (Information family role). */",
				Named("CapabilityProfile"),
				vec![
					("Capabilities", "NoticeCapabilities"),
					("Roles", "NoticeRoles"),
				],
			),
		],
	}
}

/// Closed capability labels from the owner enum in declared order.
fn Labels() -> Vec<&'static str> {
	crate::Ontology::Capabilities::Capability::ALL
		.iter()
		.map(|Each| Each.As_Str())
		.collect()
}

/// Capability roles from the owner `Role` function.
fn Roles() -> Vec<(&'static str, Map_Value)> {
	crate::Ontology::Capabilities::Capability::ALL
		.iter()
		.map(|Each| (Each.As_Str(), Map_Value::Text(Each.Role().As_Str())))
		.collect()
}

/// Communication capabilities from the owner predicate.
fn Communication() -> Vec<&'static str> {
	crate::Ontology::Capabilities::Capability::ALL
		.iter()
		.filter(|Each| (**Each).Is_Communication())
		.map(|Each| Each.As_Str())
		.collect()
}

/// Structure capabilities from the owner predicate.
fn Structure() -> Vec<&'static str> {
	crate::Ontology::Capabilities::Capability::ALL
		.iter()
		.filter(|Each| (**Each).Is_Structure())
		.map(|Each| Each.As_Str())
		.collect()
}

/// Container role labels from the owner constant.
fn Container_Roles() -> Vec<&'static str> {
	crate::Ontology::Capabilities::Container_Roles
		.iter()
		.map(|Each| Each.As_Str())
		.collect()
}

/// Container capability labels from the owner constant.
fn Container_Capabilities() -> Vec<&'static str> {
	crate::Ontology::Capabilities::Container_Capabilities
		.iter()
		.map(|Each| Each.As_Str())
		.collect()
}

/// Notice role labels from the owner constant.
fn Notice_Roles() -> Vec<&'static str> {
	crate::Ontology::Capabilities::Notice_Roles
		.iter()
		.map(|Each| Each.As_Str())
		.collect()
}

/// Notice capability labels from the owner constant.
fn Notice_Capabilities() -> Vec<&'static str> {
	crate::Ontology::Capabilities::Notice_Capabilities
		.iter()
		.map(|Each| Each.As_Str())
		.collect()
}

use crate::Mirror::Model::{self, Bare_Property, Declare_Arrow, Declare_Family, Declare_Interface, Declare_Label_Set, Declare_Record_Map, Family_Style, Map_Value, Map_Wrapper, Named, Readonly_Array, Type_Import};
