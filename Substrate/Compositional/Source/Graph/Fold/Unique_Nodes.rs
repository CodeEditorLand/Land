//! # Graph::Fold::Unique_Nodes: Unique_Nodes

/// A set of node keys, used by censuses and gates.
pub fn Fn(Nodes: &[Node]) -> BBTreeSet<String> {
	Nodes.iter().map(Node_Key).collect()
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use crate::Graph::Vocabulary::Node::{Key::Fn as Node_Key, Struct as Node};
