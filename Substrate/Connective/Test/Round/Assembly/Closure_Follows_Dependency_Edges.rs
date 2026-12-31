//! # Connective::Test::Round::Closure_Follows_Dependency_Edges

#[test]
fn Fn() {
	let Assembly = Node::Assembly("Maintain".to_string());

	let First = Node::Material("Build".to_string());

	let Second = Node::Material("Store".to_string());

	let Detached = Node::Material("Unrelated".to_string());

	let Graph = Connective_Type::Fold(
		vec![Assembly.clone(), First.clone(), Second.clone(), Detached.clone()],
		vec![
			Connection::New(Assembly.clone(), Edge::Uses, First.clone()),
			Connection::New(First.clone(), Edge::Requires, Second.clone()),
			Connection::New(Second.clone(), Edge::Evidences, Detached.clone()),
		],
	)
	.expect("fold");

	let Closed = Graph.Closure(&Assembly);

	assert_eq!(Closed.len(), 3);

	assert!(Closed.contains(&Assembly));

	assert!(Closed.contains(&First));

	assert!(Closed.contains(&Second));

	assert!(!Closed.contains(&Detached));

	assert_eq!(Graph.Roots(), vec![&Assembly]);

	assert_eq!(Graph.Leaves(), vec![&Detached]);

	let Kept =
		Graph.Subgraph(&[Assembly.clone(), First.clone()]).expect("subgraph");

	assert_eq!(Kept.Nodes.len(), 2);

	assert_eq!(Kept.Connections.len(), 1);

	assert!(Kept.Validate().is_ok());

	let Other = Connective_Type::Fold(
		vec![Detached.clone(), Node::Material("Extra".to_string())],
		vec![Connection::New(
			Detached.clone(),
			Edge::Evidences,
			Node::Material("Extra".to_string()),
		)],
	)
	.expect("other");

	let Merged = Graph.Merge(&Other).expect("merge");

	assert_eq!(Merged.Nodes.len(), 5);

	assert!(Merged.Validate().is_ok());

	assert!(Merged.Check_Digest());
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
