//! # Connective::Test::Round::Activation_Receipt_Round_Trips: activation receipt round trips

#[test]
fn Fn() {
	let R = Receipt::New::Fn(
		Invocation::New::Fn(Activation::New_With::Fn(
			Cue::New::Fn("build", Machine::ActivationMachine::Build),
			Guard::New::Fn("allowed", true),
			State::ActivationStateEnum::Active,
			Reason::ActivationReason::Allowed,
		)),
		Outcome::ActivationOutcomeEnum::Completed,
		"evidence",
	);

	let Parsed = Receipt::Parse::Fn(&Receipt::Text::Fn(&R)).expect("parse");

	assert_eq!(Receipt::Text::Fn(&R), Receipt::Text::Fn(&Parsed));

	assert!(Receipt::Check::Fn(&Parsed).is_ok());

	assert!(Receipt::Passed::Fn(&R));
}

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
