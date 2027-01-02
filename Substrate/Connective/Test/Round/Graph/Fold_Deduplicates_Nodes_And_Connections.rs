//! # Connective::Test::Round::Fold_Deduplicates_Nodes_And_Connections: fold deduplicates nodes and connections

#[test]
fn Fn() {
	let Assembly = Node::From_Kind::Fn("assembly", "A").expect("assembly node");

	let Material =
		Node::From_Kind::Fn("material", "Seal").expect("material node");

	let Connection =
		Connection::New::Fn(Assembly.clone(), Edge::Uses, Material.clone());

	let Graph = Connective::Fold::Fn(
		vec![Assembly.clone(), Material.clone(), Assembly.clone()],
		vec![Connection.clone(), Connection],
	)
	.expect("fold");

	assert_eq!(Graph.Body.Nodes.len(), 2);

	assert_eq!(Graph.Body.Connections.len(), 1);

	assert!(Connective::Check_Digest::Fn(&Graph));

	let Key = Node::Key::Fn(&Assembly);

	assert_eq!(Connective::Find::Fn(&Graph, &Key), Some(&Assembly));

	assert!(Connective::Find::Fn(&Graph, "missing:x").is_none());
}

use Compositional::Graph::{
	Structure::{Connection, Connective},
	Vocabulary::{Edge::VocabularyEdge as Edge, Node},
};
