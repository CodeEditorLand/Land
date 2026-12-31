//! # Connective::Test::Round::Assembly_Graph_Builds_Materials_And_Providers

#[test]
fn Fn() {
	let Graph = Compositional::Graph::Fold::Assembly_Graph::Fn(
		"Core",
		&["Seal".to_string()],
		&["clock".to_string()],
		&["table".to_string()],
		&[],
	)
	.expect("assembly graph");

	assert_eq!(Graph.Nodes.len(), 4);

	assert_eq!(Graph.Connections.len(), 3);

	assert!(Graph.Validate().is_ok());

	assert!(Graph.Check_Digest());

	assert_eq!(Graph.Closure(&Node::Assembly("Core".to_string())).len(), 4);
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
