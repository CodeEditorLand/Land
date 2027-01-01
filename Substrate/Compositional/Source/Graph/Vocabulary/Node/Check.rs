//! # Graph::Vocabulary::Node::Check: Node::Check

/// Check that the node has a non-empty name without key delimiters.
pub fn Fn(Node: &super::Struct) -> Result<(), String> {
	super::Validate_Node(&Node.Body)
}
