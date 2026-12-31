//! # Compositional::Test::connection_parse_refuses_extra_and_malformed_parts

#[test]
fn Fn() {
	let Valid = Connection::New(
		Node::Material(String::from("a")),
		Edge::Uses,
		Node::Provider(String::from("b")),
	);

	let Text = Valid.Key();

	assert_eq!(Connection::Parse(&Text), Some(Valid));

	assert_eq!(Connection::Parse(&format!("{Text}|extra")), None);

	assert_eq!(Connection::Parse("material:a|unknown|provider:b"), None);

	assert_eq!(Connection::Parse("material:a|uses|provider:a:b"), None);
}

use crate::Graph::{
	Structure::Connection::StructureConnection as Connection,
	Vocabulary::{Edge::VocabularyEdge as Edge, Node::VocabularyNode as Node},
};
