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
		Attribute::Struct as Attribute,
		Cell::Struct as Cell,
		Connection::Struct as Connection,
		Connective::Struct as Connective_Type,
		Port::Struct as Port,
	},
	Vocabulary::{
		Edge::Enum as Edge,
		Node::Enum as Node,
		Port_Direction::Enum as Port_Direction,
		Port_Kind::Enum as Port_Kind,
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
