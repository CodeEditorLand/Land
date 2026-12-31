//! # Connective::Test::Round::Attribute_Text_Round_Trips

#[test]
fn Fn() {
	let Attribute = Attribute::New("mode", "fast");

	assert_eq!(Attribute.Text(), "attr\tmode\tfast");

	assert!(Attribute.Check().is_ok());

	let Parsed = Attribute::Parse(&Attribute.Text()).expect("parse");

	assert_eq!(Parsed, Attribute);

	assert_eq!(Parsed.Text(), Attribute.Text());

	assert_eq!(Attribute::Parse(""), None);

	assert_eq!(Attribute::Parse("attr\tmode"), None);

	assert_eq!(Attribute::Parse("attr\t\tfast"), None);

	assert_eq!(Attribute::Parse("attr\tmode\tfast\textra"), None);

	assert_eq!(Attribute::Parse("port\tmode\tfast"), None);

	assert_eq!(Attribute::Parse("attr\tmode\tfast\n"), None);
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
