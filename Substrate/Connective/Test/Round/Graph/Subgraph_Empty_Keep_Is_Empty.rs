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
