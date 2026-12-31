//! # Connective::Test::Round::Port_Text_Round_Trips

#[test]
fn Fn() {
	let Port = Port::New("input", Port_Direction::In, Port_Kind::Token);

	assert_eq!(Port.Text(), "port\tinput\tin\ttoken");

	assert!(Port.Check().is_ok());

	let Parsed = Port::Parse(&Port.Text()).expect("parse");

	assert_eq!(Parsed, Port);

	assert_eq!(Parsed.Text(), Port.Text());

	assert_eq!(Port::Parse(""), None);

	assert_eq!(Port::Parse("port\tinput\tin"), None);

	assert_eq!(Port::Parse("port\tinput\tsideways\ttoken"), None);

	assert_eq!(Port::Parse("port\tinput\tin\tnonsense"), None);

	assert_eq!(Port::Parse("port\t\tin\ttoken"), None);

	assert_eq!(Port::Parse("node\tinput\tin\ttoken"), None);

	assert_eq!(Port::Parse("port\tinput\tin\ttoken\textra"), None);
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
