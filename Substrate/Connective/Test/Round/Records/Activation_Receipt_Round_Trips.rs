//! # Connective::Test::Round::Activation_Receipt_Round_Trips

#[test]
fn Fn() {

	let R = Receipt::Struct::New(
		Invocation::Struct::New(Activation::Struct::New_With(
			Cue::Struct::New("build", Machine::Enum::Build),

			Guard::Struct::New("allowed", true),

			State::Enum::Active,

			Reason::Enum::Allowed,
		)),

		Outcome::Enum::Completed,

		"evidence",
	);

	let Parsed = Receipt::Struct::Parse(&R.Text()).expect("parse");

	assert_eq!(R.Text(), Parsed.Text());

	assert!(Parsed.Check().is_ok());

	assert!(R.Passed());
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
