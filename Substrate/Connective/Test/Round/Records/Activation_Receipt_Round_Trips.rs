//! # Connective::Test::Round::Activation_Receipt_Round_Trips

#[test]
fn Fn() {
	let R = Receipt::ActivationReceipt::New(
		Invocation::ActivationInvocation::New(Activation::ActivationActivation::New_With(
			Cue::ActivationCue::New("build", Machine::ActivationMachine::Build),
			Guard::ActivationGuard::New("allowed", true),
			State::ActivationStateEnum::Active,
			Reason::ActivationReason::Allowed,
		)),
		Outcome::ActivationOutcomeEnum::Completed,
		"evidence",
	);

	let Parsed = Receipt::ActivationReceipt::Parse(&R.Text()).expect("parse");

	assert_eq!(R.Text(), Parsed.Text());

	assert!(Parsed.Check().is_ok());

	assert!(R.Passed());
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
