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
	Structure::Connection::Struct as Connection,
	Vocabulary::{Edge::Enum as Edge, Node::Enum as Node},
};
