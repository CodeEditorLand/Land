//! # Carrier::Mirror::Ontology::Validation: mirror rows for Interface/Ontology/Validation.ts
//!
//! ## Contract
//!
//! - `Module()` returns the typed mirror row for
//!   `Element/Common/TypeScript/Interface/Ontology/Validation.ts`.
//!
//! ## Limits
//!
//! - Rows only; no emission or file I/O.

/// The `Interface/Ontology/Validation.ts` mirror row.
pub fn Module() -> Model::Module {
	Model::Module {
		Path: "Element/Common/TypeScript/Interface/Ontology/Validation.ts",
		Header: r#"/**
 * # Common/TypeScript/Interface/Ontology/Validation: typed validation outcome for ontology rows.
 *
 * @module Interface/Ontology/Validation
 *
 * ## Contract
 *
 * - OntologyValidation is the typed outcome of the Ontology validation
 *   functions implemented in Function/Ontology.ts, mirroring Rust
 *   Carrier::Ontology::Validation laws: classification consistency, non-empty
 *   roles/capabilities, unique parents/fields/slots, relation source/target
 *   integrity, resolved registry/graph targets and acyclic hierarchy/containment.
 *
 * ## Limits
 *
 * - Type-only; runtime validators live in Function/Ontology.ts.
 */"#,
		Imports: vec![],
		Declarations: vec![Declare_Interface(
			"OntologyValidation",
			"/** Typed validation outcome for ontology rows. */",
			vec![],
			vec![],
			vec![
				Bare_Property("Valid", Named("boolean")),
				Bare_Property("Errors", Readonly_Array(Named("string"))),
			],
		)],
	}
}

use crate::Mirror::Model::{self, Bare_Property, Declare_Interface, Named, Readonly_Array};
