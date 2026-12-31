//! # Compositional::Test::parse_refuses_empty_and_unknown_kind

#[test]
fn Fn() {
	assert_eq!(Node::Parse("material:"), None);

	assert_eq!(Node::Parse("material"), None);

	assert_eq!(Node::Parse("unknown:surface"), None);
}

use crate::Graph::{
	Structure::Connection::StructureConnection as Connection,
	Vocabulary::{Edge::VocabularyEdge as Edge, Node::VocabularyNode as Node},
};
