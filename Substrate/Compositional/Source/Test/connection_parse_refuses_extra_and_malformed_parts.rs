//! # Compositional::Test::connection_parse_refuses_extra_and_malformed_parts: connection parse refuses extra and malformed parts

#[test]
fn Fn() {
	let Valid = Connection::New::Fn(
		Node::From_Kind::Fn("material", "a").expect("material node"),
		Edge::Uses,
		Node::From_Kind::Fn("provider", "b").expect("provider node"),
	);

	let Text = Connection::Key::Fn(&Valid);

	assert_eq!(Connection::Parse::Fn(&Text), Some(Valid));

	assert_eq!(Connection::Parse::Fn(&format!("{Text}|extra")), None);

	assert_eq!(Connection::Parse::Fn("material:a|unknown|provider:b"), None);

	assert_eq!(Connection::Parse::Fn("material:a|uses|provider:a:b"), None);
}

use crate::Graph::{
	Structure::Connection,
	Vocabulary::{Edge::VocabularyEdge as Edge, Node},
};
