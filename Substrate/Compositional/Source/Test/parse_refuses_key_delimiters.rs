//! # Compositional::Test::parse_refuses_key_delimiters

#[test]
fn Fn() {
	assert_eq!(
		Node::Parse("material:a:b"),
		None,
		"a second colon in the name is refused"
	);

	assert_eq!(
		Node::Parse("material:a|b"),
		None,
		"a pipe in the name is refused"
	);

	assert_eq!(Node::Parse("material:|"), None, "a bare pipe name is refused");
}

use crate::Graph::{
	Structure::Connection::StructureConnection as Connection,
	Vocabulary::{Edge::VocabularyEdge as Edge, Node::VocabularyNode as Node},
};
