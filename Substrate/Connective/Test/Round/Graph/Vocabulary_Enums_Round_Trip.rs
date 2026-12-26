//! # Connective::Test::Round::Vocabulary_Enums_Round_Trip

#[test]
fn Fn() {

	for Each in Edge::All() {
		assert_eq!(Edge::Parse(Each.Name()), Some(Each));
	}

	for Each in Port_Direction::All() {
		assert_eq!(Port_Direction::Parse(Each.Name()), Some(Each));
	}

	for Each in Port_Kind::All() {
		assert_eq!(Port_Kind::Parse(Each.Name()), Some(Each));
	}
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
