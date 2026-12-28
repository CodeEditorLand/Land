//! # Compositional::Test::parse_refuses_empty_and_unknown_kind

#[test]
fn Fn() {

	assert_eq!(Node::Parse("material:"), None);

	assert_eq!(Node::Parse("material"), None);

	assert_eq!(Node::Parse("unknown:surface"), None);
}

use crate::Graph::{
	Structure::Connection::Struct as Connection,
	Vocabulary::{Edge::Enum as Edge, Node::Enum as Node},
};
