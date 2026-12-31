//! # Graph::Structure::Connective: Connective

/// The folded graph: unique sorted nodes, unique sorted connections and one
/// stable digest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StructureConnective {
	/// Every node, sorted by canonical key.
	pub Nodes:Vec<Node>,

	/// Every connection, sorted by canonical key.
	pub Connections:Vec<Connection>,

	/// The digest of the canonical graph text.
	pub Digest:Digest,
}

pub mod Check_Digest;

pub mod Closure;

pub mod Find;

pub mod Fold;

pub mod Has;

pub mod In;

pub mod Leaves;

pub mod Merge;

pub mod Neighbors;

pub mod Out;

pub mod Parse;

pub mod Roots;

pub mod Subgraph;

pub mod Text;

pub mod Validate;

use crate::Graph::{
	Structure::Connection::StructureConnection as Connection,
	Vocabulary::{Digest::VocabularyDigest as Digest, Node::VocabularyNode as Node},
};
