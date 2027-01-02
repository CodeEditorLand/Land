//! # Compositional::Test::parse_refuses_key_delimiters: parse refuses key delimiters

#[test]
fn Fn() {
	assert_eq!(
		Node::Parse::Fn("material:a:b"),
		None,
		"a second colon in the name is refused"
	);

	assert_eq!(
		Node::Parse::Fn("material:a|b"),
		None,
		"a pipe in the name is refused"
	);

	assert_eq!(
		Node::Parse::Fn("material:|"),
		None,
		"a bare pipe name is refused"
	);
}

use crate::Graph::Vocabulary::Node;
