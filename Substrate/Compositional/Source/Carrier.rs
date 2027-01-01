//! # Compositional::Carrier: canonical Container rows and ContainerGraph projection for the connective graph
//!
//! ## Contract
//!
//! - The connective graph rows are the canonical Container rows defined in
//!   `Graph::Structure::{Cell,Port,Attribute,Connection,Connective}` and
//!   `Graph::Vocabulary::Node`; the `Graph*Row` aliases below name those same
//!   rows for downstream consumers.
//! - `Container_Graph(&Connective::Struct)` projects the folded graph into the
//!   canonical `Carrier::ContainerGraph` (nodes as `ContainerRef::Resolved`,
//!   connections as `LinkRow` with closed `RelationKind`).
//! - `Edge_Relation` maps the closed edge vocabulary onto the canonical
//!   `RelationKind::Enum`.
//!
//! ## Limits
//!
//! - Projection only; folding, cycle detection, parsing and text stay in the
//!   Graph modules.

/// Canonical graph node Container row alias.
pub type GraphNodeRow = crate::Graph::Vocabulary::Node::Struct;

/// Canonical graph connection Container row alias.
pub type GraphConnectionRow = crate::Graph::Structure::Connection::Struct;

/// Canonical graph cell Container row alias.
pub type GraphCellRow = crate::Graph::Structure::Cell::Struct;

/// Canonical graph port Container row alias.
pub type GraphPortRow = crate::Graph::Structure::Port::Struct;

/// Canonical graph attribute Container row alias.
pub type GraphAttributeRow = crate::Graph::Structure::Attribute::Struct;

/// Canonical folded connective graph Container row alias.
pub type GraphConnectiveRow = crate::Graph::Structure::Connective::Struct;

/// Maps one closed graph edge kind onto the canonical closed `RelationKind`.
pub fn Edge_Relation(
	Edge: crate::Graph::Vocabulary::Edge::VocabularyEdge,
) -> ::Carrier::RelationKind::Enum {
	use crate::Graph::Vocabulary::Edge::VocabularyEdge as Edge;

	match Edge {
		Edge::Requires => ::Carrier::RelationKind::Enum::Requires,

		Edge::Provides => ::Carrier::RelationKind::Enum::Provides,

		Edge::Binds => ::Carrier::RelationKind::Enum::MapsTo,

		Edge::Activates => ::Carrier::RelationKind::Enum::Runs,

		Edge::Guards => ::Carrier::RelationKind::Enum::Guards,

		Edge::Protects => ::Carrier::RelationKind::Enum::Supports,

		Edge::Uses => ::Carrier::RelationKind::Enum::References,

		Edge::Subscribes => ::Carrier::RelationKind::Enum::References,

		Edge::Emits => ::Carrier::RelationKind::Enum::Generates,

		Edge::Derives => ::Carrier::RelationKind::Enum::Derives,

		Edge::Evidences => ::Carrier::RelationKind::Enum::Verifies,

		Edge::Owns => ::Carrier::RelationKind::Enum::Owns,

		Edge::Borrows => ::Carrier::RelationKind::Enum::PartOf,

		Edge::Selects => ::Carrier::RelationKind::Enum::References,

		Edge::Includes => ::Carrier::RelationKind::Enum::Contains,

		Edge::Excludes => ::Carrier::RelationKind::Enum::Opposes,

		Edge::Reconciles => ::Carrier::RelationKind::Enum::EquivalentTo,
	}
}

/// Projects the folded connective graph row into the canonical
/// `ContainerGraph`.
pub fn Container_Graph(
	Graph: &crate::Graph::Structure::Connective::Struct,
) -> ::Carrier::ContainerGraph {
	let Containers: Vec<::Carrier::ContainerRef> = Graph
		.Body
		.Nodes
		.iter()
		.map(|Each| {
			::Carrier::ContainerRef::Resolved(
				crate::Graph::Vocabulary::Node::Key::Fn(Each),
				crate::Graph::Vocabulary::Node::Kind::Fn(Each).to_string(),
			)
		})
		.collect();

	let Links: Vec<::Carrier::LinkRow> = Graph
		.Body
		.Connections
		.iter()
		.map(|Each| {
			::Carrier::LinkRow {
				From: crate::Graph::Vocabulary::Node::Key::Fn(&Each.Body.From),
				To: crate::Graph::Vocabulary::Node::Key::Fn(&Each.Body.To),
				Relation: Edge_Relation(Each.Body.Edge),
				Label: Each.Body.Edge.As_Str().to_string(),
			}
		})
		.collect();

	::Carrier::ContainerGraph { Containers, Links }
}
