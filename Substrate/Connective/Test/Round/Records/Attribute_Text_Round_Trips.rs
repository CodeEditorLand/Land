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
		Attribute::Struct as Attribute,
		Cell::Struct as Cell,
		Connection::Struct as Connection,
		Connective::Struct as Connective_Type,
		Port::Struct as Port,
	},
	Vocabulary::{
		Edge::Enum as Edge,
		Node::Enum as Node,
		Port_Direction::Enum as Port_Direction,
		Port_Kind::Enum as Port_Kind,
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
