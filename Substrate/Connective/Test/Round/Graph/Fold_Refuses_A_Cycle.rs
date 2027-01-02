//! # Connective::Test::Round::Fold_Refuses_A_Cycle: fold refuses a cycle

#[test]
fn Fn() {
	let Why = Connective::Fold::Fn(
		vec![
			Node::From_Kind::Fn("assembly", "A").expect("assembly node"),
			Node::From_Kind::Fn("assembly", "B").expect("assembly node"),
		],
		vec![
			Connection::New::Fn(
				Node::From_Kind::Fn("assembly", "A").expect("assembly node"),
				Edge::Uses,
				Node::From_Kind::Fn("assembly", "B").expect("assembly node"),
			),
			Connection::New::Fn(
				Node::From_Kind::Fn("assembly", "B").expect("assembly node"),
				Edge::Uses,
				Node::From_Kind::Fn("assembly", "A").expect("assembly node"),
			),
		],
	)
	.expect_err("cycle refused");

	assert!(Why.Text().contains("cycle"));

	assert!(format!("{Why}").contains("A"));
}

use Compositional::Graph::{
	Structure::{Connection, Connective},
	Vocabulary::{Edge::VocabularyEdge as Edge, Node},
};
