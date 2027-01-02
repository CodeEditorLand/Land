//! # Connective::Test::Round::Validate_Refuses_Dangling_Connection: validate refuses dangling connection

#[test]
fn Fn() {
	let Graph = Connective::Fold::Fn(
		vec![Node::From_Kind::Fn("assembly", "Cache").expect("assembly node")],
		Vec::new(),
	)
	.expect("fold");

	let mut Broken = Graph;

	Broken.Body.Connections.push(Connection::New::Fn(
		Node::From_Kind::Fn("assembly", "Cache").expect("assembly node"),
		Edge::Uses,
		Node::From_Kind::Fn("material", "Missing").expect("material node"),
	));

	assert!(Connective::Validate::Fn(&Broken).is_err());
}

use Compositional::Graph::{
	Structure::{Connection, Connective},
	Vocabulary::{Edge::VocabularyEdge as Edge, Node},
};
