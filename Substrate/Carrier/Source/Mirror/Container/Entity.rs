//! # Carrier::Mirror::Container::Entity: mirror rows for Interface/Container/Entity.ts
//!
//! ## Contract
//!
//! - `Module()` returns the typed mirror row for
//!   `Element/Common/TypeScript/Interface/Container/Entity.ts`.
//!
//! ## Limits
//!
//! - Rows only; no emission or file I/O.

/// The `Interface/Container/Entity.ts` mirror row.
pub fn Module() -> Model::Module {
	Model::Module {
		Path: "Element/Common/TypeScript/Interface/Container/Entity.ts",
		Header: r#"/**
 * # Common/TypeScript/Interface/Container/Entity: the universal typed carrier for EntitySort.
 *
 * @module Interface/Container/Entity
 *
 * ## Contract
 *
 * - Carrier<EntitySort> = Entity = Container/Notice | Link | Facet | Channel |
 *   Placeholder | Atom.
 * - Every first-party concept with identity/status/provenance/relations is a
 *   Container<XSubject>; Link/Facet/Channel/Placeholder are Container aliases.
 *
 * ## Limits
 *
 * - Type-only; Atom is the only non-Container branch.
 */"#,
		Imports: vec![
			Model::Import { Names: vec![Type_Import("Atom")], From: "./Atom.js", Type_Only: true },
			Model::Import { Names: vec![Type_Import("ChannelNotice")], From: "./Channel.js", Type_Only: true },
			Model::Import { Names: vec![Type_Import("Container")], From: "./Container.js", Type_Only: true },
			Model::Import { Names: vec![Type_Import("Facet")], From: "./Facet.js", Type_Only: true },
			Model::Import { Names: vec![Type_Import("Kind")], From: "./Kind.js", Type_Only: true },
			Model::Import { Names: vec![Type_Import("Link"), Type_Import("RelationMarker")], From: "./Link.js", Type_Only: true },
			Model::Import { Names: vec![Type_Import("Placeholder")], From: "./Placeholder.js", Type_Only: true },
		],
		Declarations: vec![
			Declare_Alias(
				"Entity",
				"/** Universal typed carrier for EntitySort. */",
				vec![],
				Union(vec![
					Generic("Container", vec![Named("Kind")]),
					Generic("Link", vec![Named("RelationMarker")]),
					Named("Facet"),
					Named("ChannelNotice"),
					Named("Placeholder"),
					Named("Atom"),
				]),
			),
			Declare_Alias(
				"UniversalEntity",
				"/** Alias of Entity (the universal typed carrier). */",
				vec![],
				Named("Entity"),
			),
		],
	}
}

use crate::Mirror::Model::{self, Declare_Alias, Generic, Named, Type_Import, Union};
