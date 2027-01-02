//! # Carrier::Mirror::Container::Kind: mirror rows for Interface/Container/Kind.ts
//!
//! ## Contract
//!
//! - `Module()` returns the typed mirror row for
//!   `Element/Common/TypeScript/Interface/Container/Kind.ts`.
//! - `NoticeStatus`/`RelationMarker` labels and `NoticeStatusScore` read
//!   `Carrier::NoticeStatus`/`Carrier::RelationKind` `ALL`/`As_Str` and
//!   `NoticeStatus::Score` at generation time.
//!
//! ## Limits
//!
//! - Rows only; no emission or file I/O.

/// The `Interface/Container/Kind.ts` mirror row.
pub fn Module() -> Model::Module {
	Model::Module {
		Path: "Element/Common/TypeScript/Interface/Container/Kind.ts",
		Header: r#"/**
 * # Common/TypeScript/Interface/Container/Kind: the Kind schema and typed slot rows.
 *
 * @module Interface/Container/Kind
 *
 * ## Contract
 *
 * - Kind is the schema of a subject and binds typed slots: Body, Status,
 *   Authority, Rule, Origin, Measure, Context, Channel, Link, Ability, View,
 *   Store, Layout, Wire, Shape, Facets (+ Name).
 * - Closed domain enums: NoticeStatus, NoticeFacet (Facet.ts), ChannelKind
 *   (Channel.ts), RelationMarker, PlaceholderState (Placeholder.ts),
 *   ContainerDimension (Measurement.ts).
 * - Every slot row is typed; no stringly bag and no parallel slot table.
 *
 * ## Limits
 *
 * - Type declarations only; runtime constructors live in Function/Container.ts.
 */"#,
		Imports: vec![
			Model::Import { Names: vec![Type_Import("Channel")], From: "./Channel.js", Type_Only: true },
			Model::Import {
				Names: vec![
					Type_Import("ContainerCount"),
					Type_Import("ContainerMeasure"),
					Type_Import("ContainerWeight"),
				],
				From: "./Measurement.js",
				Type_Only: true,
			},
		],
		Declarations: vec![
			Declare_Family(
				"NoticeStatus",
				"/** Status of one Container/Notice row in lifecycle order. */",
				"/** Closed NoticeStatus labels and lifecycle order. */",
				Status_Labels,
				Family_Style::Typed_Object,
			),
			Declare_Record_Map(
				"NoticeStatusScore",
				"/** Portable lifecycle score (0..=100); Disabled/Missing score 0, Stub 25, FallbackOnly 60. */",
				"NoticeStatus",
				Map_Wrapper::Readonly,
				Named("number"),
				Status_Scores,
			),
			Declare_Alias("NoticeID", "/** Stable Container/Notice identity (NoticeID = EntityID). */", vec![], Named("string")),
			Declare_Alias("EntityID", "/** Stable Entity identity alias of NoticeID. */", vec![], Named("NoticeID")),
			Declare_Alias("NoticeKey", "/** Stable Notice key. */", vec![], Named("string")),
			Declare_Alias("NoticeKind", "/** Notice kind label. */", vec![], Named("string")),
			Declare_Alias("NoticePattern", "/** Notice pattern label. */", vec![], Named("string")),
			Declare_Alias("NoticeState", "/** Notice state label. */", vec![], Named("string")),
			Declare_Alias("NoticeAuthority", "/** Notice authority label. */", vec![], Named("string")),
			Declare_Family(
				"RelationMarker",
				"/** Closed relation marker family: core algebra markers plus Canonical Type Ontology markers. */",
				"/** Closed RelationMarker labels in stable order. */",
				Relation_Labels,
				Family_Style::Typed_Object,
			),
			Declare_Interface(
				"RuleFields",
				"/** Typed Rule slot row. */",
				vec![],
				vec![],
				vec![
					Bare_Property("Policy", Named("string")),
					Bare_Property("Guard", Named("string")),
					Bare_Property("Effect", Named("string")),
					Bare_Property("Reply", Named("string")),
					Bare_Property("Tier", Named("string")),
					Bare_Property("Capability", Named("string")),
				],
			),
			Declare_Interface(
				"OriginFields",
				"/** Typed Origin/provenance slot row. */",
				vec![],
				vec![],
				vec![
					Bare_Property("Generator", Named("string")),
					Bare_Property("UpstreamVersion", Named("string")),
					Bare_Property("UpstreamDigest", Named("string")),
					Bare_Property("Certificate", Named("string")),
					Bare_Property("Source", Named("string")),
				],
			),
			Declare_Interface(
				"ContextFields",
				"/** Typed Context slot row. */",
				vec![],
				vec![],
				vec![
					Bare_Property("Session", Named("string")),
					Bare_Property("Window", Named("string")),
					Bare_Property("Profile", Named("string")),
					Bare_Property("Variant", Named("string")),
					Bare_Property("Scope", Named("string")),
				],
			),
			Declare_Interface(
				"LinkFields",
				"/** Typed Link slot row: relations are Containers with status/provenance/facets/channel. */",
				vec![],
				vec![],
				vec![
					Bare_Property("Source", Named("string")),
					Bare_Property("Target", Named("string")),
					Bare_Property("Relation", Named("RelationMarker")),
					Bare_Property("Label", Named("string")),
					Bare_Property("PartOf", Named("string")),
					Bare_Property("Contains", Named("string")),
					Bare_Property("Role", Named("string")),
					Bare_Property("Cardinality", Named("string")),
					Bare_Property("Order", Named("number")),
					Bare_Property("Weight", Named("ContainerWeight")),
				],
			),
			Declare_Interface(
				"AbilityFields",
				"/** Typed Ability/capability slot row. */",
				vec![],
				vec![],
				vec![
					Bare_Property("Capability", Named("string")),
					Bare_Property("Tier", Named("string")),
					Bare_Property("Gate", Named("string")),
					Bare_Property("Authority", Named("string")),
				],
			),
			Declare_Interface(
				"ViewFields",
				"/** Typed View slot row. */",
				vec![],
				vec![],
				vec![
					Bare_Property("Kind", Named("string")),
					Bare_Property("Selector", Named("string")),
					Bare_Property("Projection", Named("string")),
					Bare_Property("Owner", Named("string")),
				],
			),
			Declare_Interface(
				"StoreFields",
				"/** Typed Store slot row. */",
				vec![],
				vec![],
				vec![
					Bare_Property("Owner", Named("string")),
					Bare_Property("Kind", Named("string")),
					Bare_Property("Key", Named("string")),
					Bare_Property("Shard", Named("string")),
					Bare_Property("Version", Named("string")),
				],
			),
			Declare_Interface(
				"LayoutFields",
				"/** Typed Layout slot row. */",
				vec![],
				vec![],
				vec![
					Bare_Property("Kind", Named("string")),
					Bare_Property("Backing", Named("string")),
					Bare_Property("Cursor", Named("string")),
					Bare_Property("Shard", Named("string")),
				],
			),
			Declare_Interface(
				"WireFields",
				"/** Typed Wire/codec slot row. */",
				vec![],
				vec![],
				vec![
					Bare_Property("Codec", Named("string")),
					Bare_Property("Transport", Named("string")),
					Bare_Property("Direction", Named("string")),
					Bare_Property("Framing", Named("string")),
				],
			),
			Declare_Interface(
				"ShapeFields",
				"/** Typed Shape slot row. */",
				vec![],
				vec![],
				vec![
					Bare_Property("Name", Named("string")),
					Bare_Property("Kind", Named("string")),
					Bare_Property("Signature", Named("string")),
					Bare_Property("Pattern", Named("string")),
				],
			),
			Declare_Alias("NoFacets", "/** No facets default: kinds that carry no facet rows use an empty tuple. */", vec![], Named("readonly []")),
			Declare_Interface(
				"Kind",
				"/** The one Kind interface carrying every associated slot type of Container. */",
				vec![],
				vec![],
				vec![
					Bare_Property("Body", Named("unknown")),
					Bare_Property("Status", Named("NoticeStatus")),
					Bare_Property("Authority", Named("string")),
					Bare_Property("Rule", Named("RuleFields")),
					Bare_Property("Origin", Named("OriginFields")),
					Bare_Property("Measure", Named("ContainerMeasure")),
					Bare_Property("Context", Named("ContextFields")),
					Bare_Property("Link", Named("LinkFields")),
					Bare_Property("Ability", Named("AbilityFields")),
					Bare_Property("View", Named("ViewFields")),
					Bare_Property("Store", Named("StoreFields")),
					Bare_Property("Layout", Named("LayoutFields")),
					Bare_Property("Wire", Named("WireFields")),
					Bare_Property("Shape", Named("ShapeFields")),
					Bare_Property("Channel", Named("Channel")),
					Bare_Property("Facets", Named("NoFacets")),
					Bare_Property("Name", Named("string")),
				],
			),
			Declare_Alias(
				"KindOf",
				"/** Any Kind whose Body is a typed row; helper for generic constructors. */",
				vec![
					Param("Body", None, None),
					Param("Name", Some(Named("string")), Some(Named("string"))),
				],
				Named("Kind & { readonly Body: Body; readonly Name: Name; }"),
			),
		],
	}
}

/// Closed status labels from the owner enum in declared order.
fn Status_Labels() -> Vec<&'static str> {
	crate::NoticeStatus::ALL.iter().map(|Each| Each.As_Str()).collect()
}

/// Lifecycle scores from the owner enum in declared order.
fn Status_Scores() -> Vec<(&'static str, Map_Value)> {
	crate::NoticeStatus::ALL
		.iter()
		.map(|Each| (Each.As_Str(), Map_Value::Number(Each.Score() as u32)))
		.collect()
}

/// Closed relation labels from the owner enum in declared order.
fn Relation_Labels() -> Vec<&'static str> {
	crate::RelationKind::ALL.iter().map(|Each| Each.As_Str()).collect()
}

use crate::Mirror::Model::{self, Bare_Property, Declare_Alias, Declare_Family, Declare_Interface, Declare_Record_Map, Family_Style, Map_Value, Map_Wrapper, Named, Param, Type_Import};
