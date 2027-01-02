//! # Connective::Test::Round::Fold_Refuses_A_Dangling_Connection: fold refuses a dangling connection

#[test]
fn Fn() {
	assert!(
		Connective::Fold::Fn(
			vec![Node::From_Kind::Fn("assembly", "A").expect("assembly node")],
			vec![Connection::New::Fn(
				Node::From_Kind::Fn("assembly", "A").expect("assembly node"),
				Edge::Uses,
				Node::From_Kind::Fn("material", "Missing")
					.expect("material node"),
			)],
		)
		.expect_err("dangling refused")
		.Text()
		.contains("missing node")
	);
}

use Compositional::Graph::{
	Structure::{Connection, Connective},
	Vocabulary::{Edge::VocabularyEdge as Edge, Node},
};
