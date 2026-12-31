//! # Connective::Test::Round::Fold_Refuses_A_Cycle

#[test]
fn Fn() {
	let Why = Connective_Type::Fold(
		vec![Node::Assembly("A".to_string()), Node::Assembly("B".to_string())],
		vec![
			Connection::New(
				Node::Assembly("A".to_string()),
				Edge::Uses,
				Node::Assembly("B".to_string()),
			),
			Connection::New(
				Node::Assembly("B".to_string()),
				Edge::Uses,
				Node::Assembly("A".to_string()),
			),
		],
	)
	.expect_err("cycle refused");

	assert!(Why.Text().contains("cycle"));

	assert!(format!("{Why}").contains("A"));
}

use Compositional::Graph::{
	Structure::{
		Attribute::StructureAttribute as Attribute,
		Cell::StructureCell as Cell,
		Connection::StructureConnection as Connection,
		Connective::StructureConnective as Connective_Type,
		Port::StructurePort as Port,
	},
	Vocabulary::{
		Edge::VocabularyEdge as Edge,
		Node::VocabularyNode as Node,
		Port_Direction::VocabularyPort_Direction as Port_Direction,
		Port_Kind::VocabularyPort_Kind as Port_Kind,
	},
};
use Operational::Activation::{
	Activation,
	Cue,
	Guard,
	Invocation,
	Machine,
	Outcome,
	Reason,
	Receipt,
	State,
};
