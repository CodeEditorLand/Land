//! # Graph::Fold::Unique_Nodes: Unique_Nodes

/// A set of nodes, used by censuses and gates.
pub fn Fn(Nodes:&[Node]) -> BBTreeSet<String> {
	Nodes.iter().map(Node::Key).collect()
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use crate::Graph::Vocabulary::Node::VocabularyNode as Node;
