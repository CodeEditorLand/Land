//! # Compositional::Test::parse_refuses_control_characters

#[test]
fn Fn() {
	for Name in ["a\tb", "a\nb", "a\rb"] {
		assert_eq!(
			Node::Parse(&format!("material:{Name}")),
			None,
			"control characters in `{Name:?}` are refused"
		);
	}
}

use crate::Graph::{
	Structure::Connection::StructureConnection as Connection,
	Vocabulary::{Edge::VocabularyEdge as Edge, Node::VocabularyNode as Node},
};
