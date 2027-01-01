//! # Graph::Structure::Connection: Connection

/// Typed body of one directed, typed graph connection Container row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Body {
	/// The source node.
	pub From: Node::Struct,

	/// The edge kind.
	pub Edge: Edge,

	/// The destination node.
	pub To: Node::Struct,
}

/// Validates one graph connection row body.
pub fn Validate_Connection(Body: &Body) -> Result<(), String> {
	Node::Check::Fn(&Body.From)?;

	Node::Check::Fn(&Body.To)?;

	Ok(())
}

::Carrier::Define_Container_Kind!(
	ConnectionKind,
	"GraphConnection",
	Body,
	Validate_Connection
);

/// Canonical graph connection Container row alias.
pub type Struct = ::Carrier::Container<ConnectionKind>;

pub mod Check;

pub mod Key;

pub mod New;

pub mod Parse;

use crate::Graph::Vocabulary::{Edge::VocabularyEdge as Edge, Node};
