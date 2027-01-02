//! # Carrier::Mirror::Container::Channel: mirror rows for Interface/Container/Channel.ts
//!
//! ## Contract
//!
//! - `Module()` returns the typed mirror row for
//!   `Element/Common/TypeScript/Interface/Container/Channel.ts`.
//! - `ChannelKind` labels come from `Carrier::ChannelKind::ALL` `As_Str`.
//!
//! ## Limits
//!
//! - Rows only; no emission or file I/O.

/// The `Interface/Container/Channel.ts` mirror row.
pub fn Module() -> Model::Module {
	Model::Module {
		Path: "Element/Common/TypeScript/Interface/Container/Channel.ts",
		Header: r#"/**
 * # Common/TypeScript/Interface/Container/Channel: core transport model carried by Container.
 *
 * @module Interface/Container/Channel
 *
 * ## Contract
 *
 * - ChannelKind is the closed channel-kind family; Channel is the typed
 *   route/transport/delivery row carried in the Channel slot of Container.
 * - ChannelNotice = Container<ChannelSubject>;
 *   NoticeChannelRoute and NoticeChannelDelivery are the typed service-transport
 *   projections of one Channel (RouteOf/DeliveryOf).
 *
 * ## Limits
 *
 * - Type declarations and closed labels only; no second transport registry.
 */"#,
		Imports: vec![
			Model::Import { Names: vec![Type_Import("Container")], From: "./Container.js", Type_Only: true },
			Model::Import { Names: vec![Type_Import("Kind"), Type_Import("NoFacets")], From: "./Kind.js", Type_Only: true },
		],
		Declarations: vec![
			Declare_Family(
				"ChannelKind",
				"/** Closed channel-kind family. */",
				"/** Closed ChannelKind labels in stable order. */",
				Labels,
				Family_Style::Typed_Object,
			),
			Declare_Interface(
				"Channel",
				"/** Typed channel row carried in Container.Channel. */",
				vec![],
				vec![],
				vec![
					Bare_Property("ChannelKind", Named("ChannelKind")),
					Bare_Property("ChannelID", Named("string")),
					Bare_Property("Route", Named("string")),
					Bare_Property("Table", Named("string")),
					Bare_Property("Dispatch", Named("string")),
					Bare_Property("Policy", Named("string")),
					Bare_Property("Filter", Named("string")),
					Bare_Property("Subscriber", Named("string")),
					Bare_Property("Direction", Named("string")),
					Bare_Property("Scope", Named("string")),
					Bare_Property("Correlation", Named("string")),
					Bare_Property("Sequence", Named("number")),
					Bare_Property("Retention", Named("string")),
					Bare_Property("Backpressure", Named("string")),
					Bare_Property("Ack", Named("string")),
					Bare_Property("Reply", Named("string")),
					Bare_Property("Wire", Named("string")),
					Bare_Property("Codec", Named("string")),
					Bare_Property("Event", Named("string")),
					Bare_Property("Message", Named("string")),
					Bare_Property("Priority", Named("string")),
					Bare_Property("Ordering", Named("string")),
					Bare_Property("Compression", Named("string")),
					Bare_Property("TransportHint", Named("string")),
				],
			),
			Declare_Interface(
				"NoticeChannelRoute",
				"/** Typed route service-transport projection of one Channel. */",
				vec![],
				vec![],
				vec![
					Bare_Property("Route", Named("string")),
					Bare_Property("Table", Named("string")),
					Bare_Property("Dispatch", Named("string")),
					Bare_Property("Direction", Named("string")),
					Bare_Property("Scope", Named("string")),
					Bare_Property("Filter", Named("string")),
					Bare_Property("Subscriber", Named("string")),
				],
			),
			Declare_Interface(
				"NoticeChannelDelivery",
				"/** Typed delivery service-transport projection of one Channel. */",
				vec![],
				vec![],
				vec![
					Bare_Property("Policy", Named("string")),
					Bare_Property("Retention", Named("string")),
					Bare_Property("Backpressure", Named("string")),
					Bare_Property("Ack", Named("string")),
					Bare_Property("Reply", Named("string")),
					Bare_Property("Correlation", Named("string")),
					Bare_Property("Sequence", Named("number")),
					Bare_Property("Wire", Named("string")),
					Bare_Property("Codec", Named("string")),
					Bare_Property("Event", Named("string")),
					Bare_Property("Message", Named("string")),
				],
			),
			Declare_Interface(
				"ChannelSubject",
				"/** Kind of one Channel Container row. */",
				vec![],
				vec!["Kind"],
				vec![
					Bare_Property("Body", Named("Channel")),
					Bare_Property("Name", Literal("Channel")),
					Bare_Property("Facets", Named("NoFacets")),
				],
			),
			Declare_Alias(
				"ChannelNotice",
				"/** Channel Notice alias: Notice<ChannelSubject> / Container<ChannelSubject>. */",
				vec![],
				Generic("Container", vec![Named("ChannelSubject")]),
			),
		],
	}
}

/// Closed channel-kind labels from the owner enum in declared order.
fn Labels() -> Vec<&'static str> {
	crate::ChannelKind::ALL.iter().map(|Each| Each.As_Str()).collect()
}

use crate::Mirror::Model::{self, Bare_Property, Declare_Alias, Declare_Family, Declare_Interface, Family_Style, Generic, Literal, Named, Type_Import};
