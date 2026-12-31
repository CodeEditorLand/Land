//! # Connective::Test::Round::Subgraph_Empty_Keep_Is_Empty

#[test]
fn Fn() {
	let Graph = Connective_Type::Fold(
		vec![Node::Assembly("Cache".to_string())],
		Vec::new(),
	)
	.expect("fold");

	let Empty = Graph.Subgraph(&[]).expect("subgraph");

	assert!(Empty.Nodes.is_empty());

	assert!(Empty.Connections.is_empty());

	assert!(Empty.Validate().is_ok());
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
