//! # Connective::Test::Round::Graph_Text_Round_Trips

#[test]
fn Fn() {
	let Connections = vec![Connection::New(
		Node::Cell("Build".to_string()),
		Edge::Uses,
		Node::Material("Seal".to_string()),
	)];

	let Graph = Connective_Type::Fold(
		vec![
			Node::Material("Seal".to_string()),
			Node::Cell("Build".to_string()),
		],
		Connections,
	)
	.expect("fold");

	let Parsed = Connective_Type::Parse(&Graph.Text()).expect("parse");

	assert_eq!(Graph.Text(), Parsed.Text());

	assert_eq!(Graph.Digest, Parsed.Digest);

	assert!(Parsed.Check_Digest());

	assert!(Parsed.Validate().is_ok());

	assert!(Connective_Type::Parse("not-a-graph-line").is_err());

	assert!(Connective_Type::Parse(&format!("{}\n\n", Parsed.Text())).is_ok());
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
