//! # Graph::Structure::Fold_Error: Fold_Error

/// A reason the fold refused the graph.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StructureFold_Error {

	/// A node has no name.
	Unnamed(String),

	/// A connection names a node that is not in the graph.
	Dangling(String),

	/// Canonical graph text could not be parsed.
	Malformed(String),

	/// A cycle was found; the nodes are the cycle in traversal order.
	Cycle(Vec<String>),
}

pub mod ImplDisplay;

pub mod ImplError;

pub mod Text;

use crate::Graph::Fold::Canonical::Fn as Canonical;
