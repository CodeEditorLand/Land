//! # Composite::Structure::Atlas::Node::Check: Node::Check

/// Check the node's own shape.
pub fn Fn(Node: &super::Struct) -> Result<(), String> {
	super::Validate_Atlas_Node(&Node.Body)
}
