//! # Connective::Test::Round::Closure_Follows_Dependency_Edges: closure follows dependency edges

#[test]
fn Fn() {
	let Assembly =
		Node::From_Kind::Fn("assembly", "Maintain").expect("assembly node");

	let First =
		Node::From_Kind::Fn("material", "Build").expect("material node");

	let Second =
		Node::From_Kind::Fn("material", "Store").expect("material node");

	let Detached =
		Node::From_Kind::Fn("material", "Unrelated").expect("material node");

	let Graph = Connective::Fold::Fn(
		vec![Assembly.clone(), First.clone(), Second.clone(), Detached.clone()],
		vec![
			Connection::New::Fn(Assembly.clone(), Edge::Uses, First.clone()),
			Connection::New::Fn(First.clone(), Edge::Requires, Second.clone()),
			Connection::New::Fn(
				Second.clone(),
				Edge::Evidences,
				Detached.clone(),
			),
		],
	)
	.expect("fold");

	let Closed = Connective::Closure::Fn(&Graph, &Assembly);

	assert_eq!(Closed.len(), 3);

	assert!(Closed.contains(&Assembly));

	assert!(Closed.contains(&First));

	assert!(Closed.contains(&Second));

	assert!(!Closed.contains(&Detached));

	assert_eq!(Connective::Roots::Fn(&Graph), vec![&Assembly]);

	assert_eq!(Connective::Leaves::Fn(&Graph), vec![&Detached]);

	let Kept =
		Connective::Subgraph::Fn(&Graph, &[Assembly.clone(), First.clone()])
			.expect("subgraph");

	assert_eq!(Kept.Body.Nodes.len(), 2);

	assert_eq!(Kept.Body.Connections.len(), 1);

	assert!(Connective::Validate::Fn(&Kept).is_ok());

	let Other = Connective::Fold::Fn(
		vec![
			Detached.clone(),
			Node::From_Kind::Fn("material", "Extra").expect("material node"),
		],
		vec![Connection::New::Fn(
			Detached.clone(),
			Edge::Evidences,
			Node::From_Kind::Fn("material", "Extra").expect("material node"),
		)],
	)
	.expect("other");

	let Merged = Connective::Merge::Fn(&Graph, &Other).expect("merge");

	assert_eq!(Merged.Body.Nodes.len(), 5);

	assert!(Connective::Validate::Fn(&Merged).is_ok());

	assert!(Connective::Check_Digest::Fn(&Merged));
}

use Compositional::Graph::{
	Structure::{Connection, Connective},
	Vocabulary::{Edge::VocabularyEdge as Edge, Node},
};
