//! # Compositional::Test::parse_refuses_empty_and_unknown_kind: parse refuses empty and unknown kind

#[test]
fn Fn() {
	assert_eq!(Node::Parse::Fn("material:"), None);

	assert_eq!(Node::Parse::Fn("material"), None);

	assert_eq!(Node::Parse::Fn("unknown:surface"), None);
}

use crate::Graph::Vocabulary::Node;
