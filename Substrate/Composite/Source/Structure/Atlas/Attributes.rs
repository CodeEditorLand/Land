//! # Composite::Structure::Atlas::Attributes: Attributes

/// Attributes as a map for callers that need lookups.
pub fn Fn(Node:&Node) -> BTreeMap<String, String> {

	Node.Attributes.iter().cloned().collect()
}

use std::collections::{BTreeMap, BTreeSet};

use crate::Structure::Atlas::{
	Attributes::Fn as Attributes,
	Node::Struct as Node,
};
