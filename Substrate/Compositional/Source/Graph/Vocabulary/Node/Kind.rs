//! # Graph::Vocabulary::Node::Kind: Node::Kind

/// The node's closed kind literal.
pub fn Fn(Node: &super::Struct) -> &'static str { Node.Body.Kind.As_Str() }
