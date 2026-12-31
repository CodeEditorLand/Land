//! # Connective::Test::Round::Fold_Deduplicates_Nodes_And_Connections

#[test]
fn Fn() {
	let Assembly = Node::Assembly("A".to_string());

	let Material = Node::Material("Seal".to_string());

	let Connection =
		Connection::New(Assembly.clone(), Edge::Uses, Material.clone());

	let Graph = Connective_Type::Fold(
		vec![Assembly.clone(), Material.clone(), Assembly.clone()],
		vec![Connection.clone(), Connection],
	)
	.expect("fold");

	assert_eq!(Graph.Nodes.len(), 2);

	assert_eq!(Graph.Connections.len(), 1);

	assert!(Graph.Check_Digest());

	assert_eq!(Graph.Find(&Assembly.Key()), Some(&Assembly));

	assert!(Graph.Find("missing:x").is_none());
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
