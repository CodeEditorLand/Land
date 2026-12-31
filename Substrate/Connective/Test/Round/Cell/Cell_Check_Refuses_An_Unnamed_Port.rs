//! # Connective::Test::Round::Cell_Check_Refuses_An_Unnamed_Port

#[test]
fn Fn() {
	assert!(
		Cell::New(
			"c".to_string(),
			vec![Port::New("", Port_Direction::In, Port_Kind::Token)],
			Vec::new(),
			String::new(),
			String::new(),
		)
		.Check()
		.is_err()
	);

	let Good = Cell::New(
		"c".to_string(),
		vec![Port::New("in", Port_Direction::In, Port_Kind::Token)],
		vec![Attribute::New("k", "v")],
		String::new(),
		String::new(),
	);

	assert!(Good.Check().is_ok());

	let Parsed = Cell::Parse(&Good.Text()).expect("parse");

	assert_eq!(Parsed, Good);

	assert_eq!(Parsed.Text(), Good.Text());

	assert_eq!(Parsed.Digest(), Good.Digest());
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
