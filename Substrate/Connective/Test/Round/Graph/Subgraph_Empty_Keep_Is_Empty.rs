//! # Connective::Test::Round::Subgraph_Empty_Keep_Is_Empty: a subgraph with an empty keep set is empty

#[test]
fn Fn() {
	let Graph = Connective::Fold::Fn(
		vec![Node::From_Kind::Fn("assembly", "Cache").expect("assembly node")],
		Vec::new(),
	)
	.expect("fold");

	let Empty = Connective::Subgraph::Fn(&Graph, &[]).expect("subgraph");

	assert!(Empty.Body.Nodes.is_empty());

	assert!(Empty.Body.Connections.is_empty());

	assert!(Connective::Validate::Fn(&Empty).is_ok());
}

use Compositional::Graph::{Structure::Connective, Vocabulary::Node};
