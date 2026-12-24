//! # Composite::Structure::Atlas::Attributes: Attributes

use std::collections::{BTreeMap, BTreeSet};

use crate::Structure::Atlas::Node::Struct as Node;
use crate::Structure::Atlas::Attributes::Fn as Attributes;

/// Attributes as a map for callers that need lookups.
pub fn Fn(Node:&Node) -> BTreeMap<String, String> {
	Node.Attributes.iter().cloned().collect()
}
