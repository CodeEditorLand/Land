//! # Connective::Test::Round::Node_And_Connection_Round_Trip

#[test]
fn Fn() {
	for Each in [
		Node::Material("Seal".to_string()),
		Node::Provider("clock".to_string()),
		Node::Assembly("Cache".to_string()),
		Node::Cell("Build".to_string()),
		Node::Route("Open".to_string()),
	] {
		assert_eq!(Node::Parse(&Each.Key()), Some(Each.clone()));

		assert!(Each.Check().is_ok());
	}

	let Connection = Connection::New(
		Node::Assembly("Cache".to_string()),
		Edge::Uses,
		Node::Material("Seal".to_string()),
	);

	assert_eq!(Connection::Parse(&Connection.Key()), Some(Connection.clone()));

	assert!(Connection.Check().is_ok());

	assert!(Node::Parse("unknown:x").is_none());

	assert!(Node::Parse("material:").is_none());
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
