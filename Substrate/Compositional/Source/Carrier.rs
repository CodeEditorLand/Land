//! # Compositional::Carrier: canonical Container rows and ContainerGraph projection for the connective graph
//!
//! ## Contract
//!
//! - `GraphNodeKind`, `GraphConnectionKind`, `GraphCellKind`, `GraphPortKind`,
//!   `GraphAttributeKind` and `GraphConnectiveKind` are the canonical Container
//!   subjects for the connective graph; each `*Row` alias is
//!   `Carrier::Container<*Kind>`.
//! - `Container_Graph(&Connective)` projects the folded graph into the
//!   canonical `Carrier::ContainerGraph` (nodes as `ContainerRef::Resolved`,
//!   connections as `LinkRow` with closed `RelationKind`).
//! - `Edge_Relation` maps the closed edge vocabulary onto the canonical
//!   `RelationKind::Enum`.
//!
//! ## Limits
//!
//! - Projection only; folding, cycle detection, parsing and text stay in the
//!   Graph modules.

/// Typed body of one graph node row.
pub mod GraphNodeBody {
	/// One graph node row body.
	#[derive(Debug, Clone, PartialEq, Eq, Default)]
	pub struct CarrierGraphNodeBody {
		/// Node kind label.
		pub Kind: String,
		/// Node name.
		pub Name: String,
		/// Canonical node key.
		pub Key: String,
		/// Producing verb or binary.
		pub Provenance: String,
	}
}
/// Validates one graph node row body.
pub fn Validate_Graph_Node(
	Body: &GraphNodeBody::CarrierGraphNodeBody,
) -> Result<(), String> {
	if Body.Key.trim().is_empty() || Body.Kind.trim().is_empty() {
		return Err(String::from("graph-node: key and kind must not be empty"));
	}
	Ok(())
}
::Carrier::Define_Container_Kind!(
	GraphNodeKind,
	"GraphNode",
	GraphNodeBody::CarrierGraphNodeBody,
	Validate_Graph_Node
);
/// Canonical graph node Container row alias.
pub type GraphNodeRow = ::Carrier::Container<GraphNodeKind>;
/// Projects one graph node into its canonical Container row.
pub fn GraphNode_From(
	Node: &crate::Graph::Vocabulary::Node::VocabularyNode,
) -> GraphNodeRow {
	let Key = Node.Key();
	GraphNodeKind::Row_Of(
		Key.clone(),
		GraphNodeBody::CarrierGraphNodeBody {
			Kind: Node.Kind().to_string(),
			Name: Node.Name().to_string(),
			Key,
			Provenance: String::from("Compositional::Graph"),
		},
	)
}

/// Typed body of one graph connection row.
pub mod GraphConnectionBody {
	/// One graph connection row body.
	#[derive(Debug, Clone, PartialEq, Eq, Default)]
	pub struct CarrierGraphConnectionBody {
		/// Source node key.
		pub From: String,
		/// Destination node key.
		pub To: String,
		/// Edge kind label.
		pub Edge: String,
		/// Canonical connection key.
		pub Key: String,
		/// Producing verb or binary.
		pub Provenance: String,
	}
}
/// Validates one graph connection row body.
pub fn Validate_Graph_Connection(
	Body: &GraphConnectionBody::CarrierGraphConnectionBody,
) -> Result<(), String> {
	if Body.From.trim().is_empty() || Body.To.trim().is_empty() {
		return Err(String::from(
			"graph-connection: endpoints must not be empty",
		));
	}
	Ok(())
}
::Carrier::Define_Container_Kind!(
	GraphConnectionKind,
	"GraphConnection",
	GraphConnectionBody::CarrierGraphConnectionBody,
	Validate_Graph_Connection
);
/// Canonical graph connection Container row alias.
pub type GraphConnectionRow = ::Carrier::Container<GraphConnectionKind>;
/// Projects one connection into its canonical Container row.
pub fn GraphConnection_From(
	Connection: &crate::Graph::Structure::Connection::StructureConnection,
) -> GraphConnectionRow {
	let Key = Connection.Key();
	GraphConnectionKind::Row_Of(
		Key.clone(),
		GraphConnectionBody::CarrierGraphConnectionBody {
			From: Connection.From.Key(),
			To: Connection.To.Key(),
			Edge: Connection.Edge.Name().to_string(),
			Key,
			Provenance: String::from("Compositional::Graph"),
		},
	)
}

/// Typed body of one graph cell row.
pub mod GraphCellBody {
	/// One graph cell row body.
	#[derive(Debug, Clone, PartialEq, Eq, Default)]
	pub struct CarrierGraphCellBody {
		/// Stable cell identity.
		pub ID: String,
		/// Port names in order.
		pub Ports: Vec<String>,
		/// Attribute names in order.
		pub Attributes: Vec<String>,
		/// Forward template/body.
		pub Body: String,
		/// Emitted bitstream.
		pub Bitstream: String,
		/// Producing verb or binary.
		pub Provenance: String,
	}
}
/// Validates one graph cell row body.
pub fn Validate_Graph_Cell(
	Body: &GraphCellBody::CarrierGraphCellBody,
) -> Result<(), String> {
	if Body.ID.trim().is_empty() {
		return Err(String::from("graph-cell: identity must not be empty"));
	}
	Ok(())
}
::Carrier::Define_Container_Kind!(
	GraphCellKind,
	"GraphCell",
	GraphCellBody::CarrierGraphCellBody,
	Validate_Graph_Cell
);
/// Canonical graph cell Container row alias.
pub type GraphCellRow = ::Carrier::Container<GraphCellKind>;
/// Projects one graph cell into its canonical Container row.
pub fn GraphCell_From(
	Cell: &crate::Graph::Structure::Cell::StructureCell,
) -> GraphCellRow {
	GraphCellKind::Row_Of(
		Cell.ID.clone(),
		GraphCellBody::CarrierGraphCellBody {
			ID: Cell.ID.clone(),
			Ports: Cell.Ports.iter().map(|Each| Each.Name.clone()).collect(),
			Attributes: Cell
				.Attributes
				.iter()
				.map(|Each| Each.Name.clone())
				.collect(),
			Body: Cell.Body.clone(),
			Bitstream: Cell.Bitstream.clone(),
			Provenance: String::from("Compositional::Graph"),
		},
	)
}

/// Typed body of one graph port row.
pub mod GraphPortBody {
	/// One graph port row body.
	#[derive(Debug, Clone, PartialEq, Eq, Default)]
	pub struct CarrierGraphPortBody {
		/// Port name.
		pub Name: String,
		/// Direction label.
		pub Direction: String,
		/// Carried kind label.
		pub Kind: String,
		/// Producing verb or binary.
		pub Provenance: String,
	}
}
/// Validates one graph port row body.
pub fn Validate_Graph_Port(
	Body: &GraphPortBody::CarrierGraphPortBody,
) -> Result<(), String> {
	if Body.Name.trim().is_empty() {
		return Err(String::from("graph-port: name must not be empty"));
	}
	Ok(())
}
::Carrier::Define_Container_Kind!(
	GraphPortKind,
	"GraphPort",
	GraphPortBody::CarrierGraphPortBody,
	Validate_Graph_Port
);
/// Canonical graph port Container row alias.
pub type GraphPortRow = ::Carrier::Container<GraphPortKind>;
/// Projects one graph port into its canonical Container row.
pub fn GraphPort_From(
	Port: &crate::Graph::Structure::Port::StructurePort,
) -> GraphPortRow {
	GraphPortKind::Row_Of(
		Port.Name.clone(),
		GraphPortBody::CarrierGraphPortBody {
			Name: Port.Name.clone(),
			Direction: Port.Direction.Name().to_string(),
			Kind: Port.Kind.Name().to_string(),
			Provenance: String::from("Compositional::Graph"),
		},
	)
}

/// Typed body of one graph attribute row.
pub mod GraphAttributeBody {
	/// One graph attribute row body.
	#[derive(Debug, Clone, PartialEq, Eq, Default)]
	pub struct CarrierGraphAttributeBody {
		/// Attribute name.
		pub Name: String,
		/// Attribute value.
		pub Value: String,
		/// Producing verb or binary.
		pub Provenance: String,
	}
}
/// Validates one graph attribute row body.
pub fn Validate_Graph_Attribute(
	Body: &GraphAttributeBody::CarrierGraphAttributeBody,
) -> Result<(), String> {
	if Body.Name.trim().is_empty() {
		return Err(String::from("graph-attribute: name must not be empty"));
	}
	Ok(())
}
::Carrier::Define_Container_Kind!(
	GraphAttributeKind,
	"GraphAttribute",
	GraphAttributeBody::CarrierGraphAttributeBody,
	Validate_Graph_Attribute
);
/// Canonical graph attribute Container row alias.
pub type GraphAttributeRow = ::Carrier::Container<GraphAttributeKind>;
/// Projects one graph attribute into its canonical Container row.
pub fn GraphAttribute_From(
	Attribute: &crate::Graph::Structure::Attribute::StructureAttribute,
) -> GraphAttributeRow {
	GraphAttributeKind::Row_Of(
		format!("{}:{}", Attribute.Name, Attribute.Value),
		GraphAttributeBody::CarrierGraphAttributeBody {
			Name: Attribute.Name.clone(),
			Value: Attribute.Value.clone(),
			Provenance: String::from("Compositional::Graph"),
		},
	)
}

/// Typed body of one folded connective graph row.
pub mod GraphConnectiveBody {
	/// One folded connective graph row body.
	#[derive(Debug, Clone, PartialEq, Eq, Default)]
	pub struct CarrierGraphConnectiveBody {
		/// Node keys in canonical order.
		pub Nodes: Vec<String>,
		/// Connection keys in canonical order.
		pub Connections: Vec<String>,
		/// Stable graph digest.
		pub Digest: String,
		/// Producing verb or binary.
		pub Provenance: String,
	}
}
/// Validates one folded connective graph row body.
pub fn Validate_Graph_Connective(
	Body: &GraphConnectiveBody::CarrierGraphConnectiveBody,
) -> Result<(), String> {
	if Body.Digest.trim().is_empty() {
		return Err(String::from("graph-connective: digest must not be empty"));
	}
	Ok(())
}
::Carrier::Define_Container_Kind!(
	GraphConnectiveKind,
	"GraphConnective",
	GraphConnectiveBody::CarrierGraphConnectiveBody,
	Validate_Graph_Connective
);
/// Canonical folded connective graph Container row alias.
pub type GraphConnectiveRow = ::Carrier::Container<GraphConnectiveKind>;
/// Projects one folded connective graph into its canonical Container row.
pub fn GraphConnective_From(
	Graph: &crate::Graph::Structure::Connective::StructureConnective,
) -> GraphConnectiveRow {
	GraphConnectiveKind::Row_Of(
		Graph.Digest.clone(),
		GraphConnectiveBody::CarrierGraphConnectiveBody {
			Nodes: Graph.Nodes.iter().map(|Each| Each.Key()).collect(),
			Connections: Graph
				.Connections
				.iter()
				.map(|Each| Each.Key())
				.collect(),
			Digest: Graph.Digest.clone(),
			Provenance: String::from("Compositional::Graph"),
		},
	)
}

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

/// Projects the folded connective graph into the canonical `ContainerGraph`.
pub fn Container_Graph(
	Graph: &crate::Graph::Structure::Connective::StructureConnective,
) -> ::Carrier::ContainerGraph {
	let Containers: Vec<::Carrier::ContainerRef> = Graph
		.Nodes
		.iter()
		.map(|Each| {
			::Carrier::ContainerRef::Resolved(
				Each.Key(),
				Each.Kind().to_string(),
			)
		})
		.collect();
	let Links: Vec<::Carrier::LinkRow> = Graph
		.Connections
		.iter()
		.map(|Each| {
			::Carrier::LinkRow {
				From: Each.From.Key(),
				To: Each.To.Key(),
				Relation: Edge_Relation(Each.Edge),
				Label: Each.Edge.Name().to_string(),
			}
		})
		.collect();
	::Carrier::ContainerGraph { Containers, Links }
}
use ::Carrier::ContainerRow;
