//! # Connective::Test::Round::Node_And_Connection_Round_Trip: node and connection round trip

#[test]
fn Fn() {
	for Each in [
		Node::From_Kind::Fn("material", "Seal").expect("material node"),
		Node::From_Kind::Fn("provider", "clock").expect("provider node"),
		Node::From_Kind::Fn("assembly", "Cache").expect("assembly node"),
		Node::From_Kind::Fn("cell", "Build").expect("cell node"),
		Node::From_Kind::Fn("route", "Open").expect("route node"),
	] {
		let Key = Node::Key::Fn(&Each);

		assert_eq!(Node::Parse::Fn(&Key), Some(Each.clone()));

		assert!(Node::Check::Fn(&Each).is_ok());
	}

	let Connection = Connection::New::Fn(
		Node::From_Kind::Fn("assembly", "Cache").expect("assembly node"),
		Edge::Uses,
		Node::From_Kind::Fn("material", "Seal").expect("material node"),
	);

	let Key = Connection::Key::Fn(&Connection);

	assert_eq!(Connection::Parse::Fn(&Key), Some(Connection.clone()));

	assert!(Connection::Check::Fn(&Connection).is_ok());

	assert!(Node::Parse::Fn("unknown:x").is_none());

	assert!(Node::Parse::Fn("material:").is_none());
}

use Compositional::Graph::{
	Structure::Connection,
	Vocabulary::{Edge::VocabularyEdge as Edge, Node},
};
