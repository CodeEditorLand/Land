//! # Compositional::Test::parse_accepts_valid_key_and_round_trips

#[test]
fn Fn() {

	let Parsed = Node::Parse("material:surface").expect("a valid node parses");

	assert_eq!(Parsed, Node::Material(String::from("surface")));

	assert_eq!(Parsed.Key(), "material:surface");

	assert_eq!(Node::Parse(&Parsed.Key()), Some(Parsed));
}

use crate::Graph::{
	Structure::Connection::Struct as Connection,
	Vocabulary::{Edge::Enum as Edge, Node::Enum as Node},
};
