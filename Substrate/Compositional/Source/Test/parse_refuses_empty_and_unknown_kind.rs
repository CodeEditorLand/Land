//! # Compositional::Test::parse_refuses_empty_and_unknown_kind

use crate::Graph::{
	Structure::Connection::Struct as Connection,
	Vocabulary::{Edge::Enum as Edge, Node::Enum as Node},
};

#[test]
fn Fn() {
	assert_eq!(Node::Parse("material:"), None);

	assert_eq!(Node::Parse("material"), None);

	assert_eq!(Node::Parse("unknown:surface"), None);
}
