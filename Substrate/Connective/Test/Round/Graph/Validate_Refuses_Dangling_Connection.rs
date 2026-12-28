//! # Connective::Test::Round::Validate_Refuses_Dangling_Connection

#[test]
fn Fn() {

	assert!(
		Connective_Type {
			Connections:vec![Connection::New(
				Node::Assembly("Cache".to_string()),

				Edge::Uses,

				Node::Material("Missing".to_string()),
			)],

			Digest:String::new(),

			Nodes:vec![Node::Assembly("Cache".to_string())],
		}
		.Validate()
		.is_err()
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
