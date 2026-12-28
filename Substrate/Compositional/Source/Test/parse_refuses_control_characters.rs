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
	Structure::Connection::Struct as Connection,
	Vocabulary::{Edge::Enum as Edge, Node::Enum as Node},
};
