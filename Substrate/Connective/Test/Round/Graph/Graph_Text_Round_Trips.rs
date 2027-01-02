//! # Connective::Test::Round::Graph_Text_Round_Trips: graph text round trips

#[test]
fn Fn() {
	let Connections = vec![Connection::New::Fn(
		Node::From_Kind::Fn("cell", "Build").expect("cell node"),
		Edge::Uses,
		Node::From_Kind::Fn("material", "Seal").expect("material node"),
	)];

	let Graph = Connective::Fold::Fn(
		vec![
			Node::From_Kind::Fn("material", "Seal").expect("material node"),
			Node::From_Kind::Fn("cell", "Build").expect("cell node"),
		],
		Connections,
	)
	.expect("fold");

	let Text = Connective::Text::Fn(&Graph);

	let Parsed = Connective::Parse::Fn(&Text).expect("parse");

	assert_eq!(Connective::Text::Fn(&Parsed), Text);

	assert_eq!(Graph.Body.Digest, Parsed.Body.Digest);

	assert!(Connective::Check_Digest::Fn(&Parsed));

	assert!(Connective::Validate::Fn(&Parsed).is_ok());

	assert!(Connective::Parse::Fn("not-a-graph-line").is_err());

	assert!(Connective::Parse::Fn(&format!("{}\n\n", Text)).is_ok());
}

use Compositional::Graph::{
	Structure::{Connection, Connective},
	Vocabulary::{Edge::VocabularyEdge as Edge, Node},
};
