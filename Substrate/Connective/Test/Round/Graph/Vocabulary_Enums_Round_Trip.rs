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
