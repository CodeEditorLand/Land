//! # Connective::Test::Round::Activation_Receipt_Round_Trips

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

#[test]
fn Fn() {
	let R = Receipt::New(
		Invocation::New(Activation::New_With(
			Cue::New("build", Machine::Build),
			Guard::New("allowed", true),
			State::Active,
			Reason::Allowed,
		)),
		Outcome::Completed,
		"evidence",
	);

	let Parsed = Receipt::Parse(&R.Text()).expect("parse");

	assert_eq!(R.Text(), Parsed.Text());

	assert!(Parsed.Check().is_ok());

	assert!(R.Passed());
}
