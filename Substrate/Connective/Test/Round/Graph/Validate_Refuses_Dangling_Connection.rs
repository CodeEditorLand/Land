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
