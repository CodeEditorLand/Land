//! # Carrier::Mirror::Container::Container: mirror rows for Interface/Container/Container.ts
//!
//! ## Contract
//!
//! - `Module()` returns the typed mirror row for
//!   `Element/Common/TypeScript/Interface/Container/Container.ts`.
//!
//! ## Limits
//!
//! - Rows only; no emission or file I/O.

/// The `Interface/Container/Container.ts` mirror row.
pub fn Module() -> Model::Module {
	Model::Module {
		Path: "Element/Common/TypeScript/Interface/Container/Container.ts",
		Header: r#"/**
 * # Common/TypeScript/Interface/Container/Container: the universal row/container constructor.
 *
 * @module Interface/Container/Container
 *
 * ## Contract
 *
 * - Container<Subject: Kind> is the universal record/container constructor;
 *   Notice<Subject> = Container<Subject> (alias/role) and Row<Subject> =
 *   Container<Subject>.
 * - The same value has two roles: Item in a parent Container (Notice/Item view)
 *   and Container of its slots/facets/links/members (Container view).
 * - Container is the most nestable type: it can contain Containers of any Kind
 *   including itself; logical nesting is rows plus Contains/PartOf Links and
 *   Members/Children is an indexed view over those links (no parallel child list).
 * - ContainerRef = Resolved(EntityID, TypeTag) | Inline(Atom) |
 *   Pending(PlaceholderID); Nest = Container<ContainerKind>.
 *
 * ## Limits
 *
 * - Type declarations only; runtime constructors live in Function/Container.ts.
 */"#,
		Imports: vec![
			Model::Import { Names: vec![Type_Import("Atom")], From: "./Atom.js", Type_Only: true },
			Model::Import {
				Names: vec![
					Type_Import("EntityID"),
					Type_Import("Kind"),
					Type_Import("NoFacets"),
					Type_Import("NoticeID"),
					Type_Import("NoticeStatus"),
				],
				From: "./Kind.js",
				Type_Only: true,
			},
		],
		Declarations: vec![
			Declare_Interface(
				"Container",
				"/** The one universal record/container row; all concrete rows are aliases of this. */",
				vec![
					Param("Subject", Some(Named("Kind")), Some(Named("Kind"))),
					Param("Body", None, Some(Named("Subject[\"Body\"]"))),
					Param("Status", None, Some(Named("Subject[\"Status\"]"))),
					Param("Authority", None, Some(Named("Subject[\"Authority\"]"))),
					Param("Rule", None, Some(Named("Subject[\"Rule\"]"))),
					Param("Origin", None, Some(Named("Subject[\"Origin\"]"))),
					Param("Measure", None, Some(Named("Subject[\"Measure\"]"))),
					Param("Context", None, Some(Named("Subject[\"Context\"]"))),
					Param("Channel", None, Some(Named("Subject[\"Channel\"]"))),
					Param("Link", None, Some(Named("Subject[\"Link\"]"))),
					Param("Ability", None, Some(Named("Subject[\"Ability\"]"))),
					Param("View", None, Some(Named("Subject[\"View\"]"))),
					Param("Store", None, Some(Named("Subject[\"Store\"]"))),
					Param("Layout", None, Some(Named("Subject[\"Layout\"]"))),
					Param("Wire", None, Some(Named("Subject[\"Wire\"]"))),
					Param("Shape", None, Some(Named("Subject[\"Shape\"]"))),
					Param("Facets", None, Some(Named("Subject[\"Facets\"]"))),
				],
				vec![],
				vec![
					Property("NoticeID", "/** Stable Container/Notice identity. */", Named("NoticeID")),
					Property("Body", "/** Typed body row. */", Named("Body")),
					Property("Status", "/** Typed lifecycle status. */", Named("Status")),
					Property("Authority", "/** Typed authority. */", Named("Authority")),
					Property("Rule", "/** Typed rule/policy slot. */", Named("Rule")),
					Property("Origin", "/** Typed origin/provenance slot. */", Named("Origin")),
					Property("Measure", "/** Typed measurement slot (Container is the unit of measurement). */", Named("Measure")),
					Property("Context", "/** Typed context slot. */", Named("Context")),
					Property("Channel", "/** Typed channel route/transport/delivery slot. */", Named("Channel")),
					Property("Link", "/** Typed relation slot. */", Named("Link")),
					Property("Ability", "/** Typed ability/capability slot. */", Named("Ability")),
					Property("View", "/** Typed view slot. */", Named("View")),
					Property("Store", "/** Typed store slot. */", Named("Store")),
					Property("Layout", "/** Typed layout slot. */", Named("Layout")),
					Property("Wire", "/** Typed wire/codec slot. */", Named("Wire")),
					Property("Shape", "/** Typed shape slot. */", Named("Shape")),
					Property("Facets", "/** Typed facet collection. */", Named("Facets")),
				],
			),
			Declare_Alias(
				"Notice",
				"/** Notice alias/role of Container: the Item view of the same universal row. */",
				vec![Param("Subject", Some(Named("Kind")), Some(Named("Kind")))],
				Generic("Container", vec![Named("Subject")]),
			),
			Declare_Alias(
				"Row",
				"/** Canonical generic typed row alias: Row<Subject> = Container<Subject>. */",
				vec![Param("Subject", Some(Named("Kind")), Some(Named("Kind")))],
				Generic("Container", vec![Named("Subject")]),
			),
			Declare_Alias(
				"ContainerRef",
				"/** Reference to one Container: resolved entity, inline atom or pending placeholder. */",
				vec![],
				Union(vec![
					Named("{ readonly Kind: \"Resolved\"; readonly EntityID: EntityID; readonly TypeTag: string }"),
					Named("{ readonly Kind: \"Inline\"; readonly Atom: Atom }"),
					Named("{ readonly Kind: \"Pending\"; readonly PlaceholderID: string }"),
				]),
			),
			Declare_Interface(
				"ContainerFields",
				"/** Typed body of one nested Container row. */",
				vec![],
				vec![],
				vec![Property("Members", "/** Members view over Contains/PartOf Links. */", Readonly_Array(Named("ContainerRef")))],
			),
			Declare_Interface(
				"ContainerKind",
				"/** Kind of a nested Container row (Nest = Container<ContainerKind>). */",
				vec![],
				vec!["Kind"],
				vec![
					Bare_Property("Body", Named("ContainerFields")),
					Bare_Property("Name", Literal("Container")),
					Bare_Property("Facets", Named("NoFacets")),
				],
			),
			Declare_Alias(
				"Nest",
				"/** Nest: the most nestable Container row. */",
				vec![],
				Generic("Container", vec![Named("ContainerKind")]),
			),
			Declare_Alias("ContainerID", "/** Default Container identity prefix helper type. */", vec![], Named("NoticeID")),
			Declare_Alias("ContainerRowStatus", "/** Status slot alias re-export. */", vec![], Named("NoticeStatus")),
		],
	}
}

use crate::Mirror::Model::{self, Bare_Property, Declare_Alias, Declare_Interface, Generic, Literal, Named, Param, Property, Readonly_Array, Type_Import, Union};
