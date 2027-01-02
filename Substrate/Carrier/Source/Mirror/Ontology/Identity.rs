//! # Carrier::Mirror::Ontology::Identity: mirror rows for Interface/Ontology/Identity.ts
//!
//! ## Contract
//!
//! - `Module()` returns the typed mirror row for
//!   `Element/Common/TypeScript/Interface/Ontology/Identity.ts`.
//!
//! ## Limits
//!
//! - Rows only; no emission or file I/O.

/// The `Interface/Ontology/Identity.ts` mirror row.
pub fn Module() -> Model::Module {
	Model::Module {
		Path: "Element/Common/TypeScript/Interface/Ontology/Identity.ts",
		Header: r#"/**
 * # Common/TypeScript/Interface/Ontology/Identity: canonical type identity.
 *
 * @module Interface/Ontology/Identity
 *
 * ## Contract
 *
 * - TypeID is the canonical identity of one TypeDescriptor and equals
 *   NoticeID/EntityID (Container row identity); FamilyID identifies a TypeFamily
 *   descriptor row. No separate type-identity registry exists.
 */"#,
		Imports: vec![
			Model::Import { Names: vec![Type_Import("EntityID"), Type_Import("NoticeID")], From: "../Container.js", Type_Only: true },
		],
		Declarations: vec![
			Declare_Alias("TypeID", "/** Canonical type identity (NoticeID/EntityID of the TypeDescriptor row). */", vec![], Named("NoticeID")),
			Declare_Alias("FamilyID", "/** Canonical family identity (NoticeID of the TypeFamily descriptor row). */", vec![], Named("EntityID")),
		],
	}
}

use crate::Mirror::Model::{self, Declare_Alias, Named, Type_Import};
