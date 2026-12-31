//! # Connective::Test::Round::Fold_Refuses_A_Dangling_Connection

#[test]
fn Fn() {
	assert!(
		Connective_Type::Fold(
			vec![Node::Assembly("A".to_string())],
			vec![Connection::New(
				Node::Assembly("A".to_string()),
				Edge::Uses,
				Node::Material("Missing".to_string()),
			)],
		)
		.expect_err("dangling refused")
		.Text()
		.contains("missing node")
	);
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
