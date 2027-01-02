//! # Carrier::Mirror::Ontology::Barrel: mirror rows for Interface/Ontology.ts
//!
//! ## Contract
//!
//! - `Module()` returns the typed mirror row for
//!   `Element/Common/TypeScript/Interface/Ontology.ts`, the Ontology barrel
//!   re-exporting each leaf module in stable order.
//!
//! ## Limits
//!
//! - Rows only; no emission or file I/O.

/// The `Interface/Ontology.ts` barrel mirror row.
pub fn Module() -> Model::Module {
	Model::Module {
		Path: "Element/Common/TypeScript/Interface/Ontology.ts",
		Header: r#"/**
 * # Common/TypeScript/Interface/Ontology: Canonical Type Ontology barrel inside the Container/Carrier algebra.
 *
 * @module Interface/Ontology
 *
 * ## Contract
 *
 * - Metadata/classification layer inside Container/Carrier, never a parallel
 *   architecture: TypeDescriptor is a Container row, TypeRegistry is a Container
 *   registry view, TypeGraph is the Notice/Link graph, TypeRelation is
 *   Link<R>, TypeSchema is Kind, TypeInstance is Entity.
 * - Canonical names mirror Rust Common::Ontology: TypeID, FamilyID, TypeFamily,
 *   TypeCategory, MetaType, TypeRole, Capability, TypeDescriptor, TypeField,
 *   SlotDescriptor, TypeLink, TypeRelation, TypeRegistry,
 *   TypeGraph, TypeSchema, TypeInstance, UniversalType.
 * - Multiple families/roles/capabilities per type; no inheritance tree.
 *
 * ## Limits
 *
 * - Type declarations and closed label constants; runtime constructors live in
 *   @codeeditorland/common/Target/Function/Ontology.js.
 */"#,
		Imports: vec![],
		Declarations: vec![
			Model::Declaration::Export_All { From: "./Ontology/Capabilities.js" },
			Model::Declaration::Export_All { From: "./Ontology/Classification.js" },
			Model::Declaration::Export_All { From: "./Ontology/Descriptor.js" },
			Model::Declaration::Export_All { From: "./Ontology/Identity.js" },
			Model::Declaration::Export_All { From: "./Ontology/Instances.js" },
			Model::Declaration::Export_All { From: "./Ontology/Registry.js" },
			Model::Declaration::Export_All { From: "./Ontology/Relations.js" },
			Model::Declaration::Export_All { From: "./Ontology/UniversalType.js" },
			Model::Declaration::Export_All { From: "./Ontology/Validation.js" },
		],
	}
}

use crate::Mirror::Model;
