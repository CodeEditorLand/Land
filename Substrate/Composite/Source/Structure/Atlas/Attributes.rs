//! # Composite::Structure::Atlas::Attributes: Attributes

/// Attributes as a map for callers that need lookups.
pub fn Fn(Node: &Node) -> BBTreeMap<String, String> {
	Node.Body.Attributes.iter().cloned().collect()
}

use bbtree::unsync::BBTreeMap;

use crate::Structure::Atlas::{
	Attributes::Fn as Attributes,
	Node::Struct as Node,
};
