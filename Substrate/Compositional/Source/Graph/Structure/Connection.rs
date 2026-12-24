//! # Graph::Structure::Connection: Connection

/// One directed, typed connection.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Struct {
	/// The source node.
	pub From:Node,

	/// The edge kind.
	pub Edge:Edge,

	/// The destination node.
	pub To:Node,
}

pub mod Check;

pub mod Key;

pub mod New;

pub mod Parse;

use crate::Graph::Vocabulary::Node::Enum as Node;
use crate::Graph::Vocabulary::Edge::Enum as Edge;
