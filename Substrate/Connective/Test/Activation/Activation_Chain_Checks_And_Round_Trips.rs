//! # Connective::Test::Activation::Activation_Chain_Checks_And_Round_Trips: activation chain checks and round trips

#[test]
fn Fn() {
	let mut Active = Activation::New::Fn(
		Cue::New::Fn("build.cell", Machine::ActivationMachine::Build),
		Guard::New::Fn("allowed", true),
	);

	Activation::Check::Fn(&Active).unwrap();

	assert!(!Activation::Is_Active::Fn(&Active));

	Activation::Transition::Fn(&mut Active, State::ActivationStateEnum::Active)
		.unwrap();

	assert!(Activation::Is_Active::Fn(&Active));

	assert_eq!(
		Activation::Text::Fn(
			&Activation::Parse::Fn(&Activation::Text::Fn(&Active)).unwrap()
		),
		Activation::Text::Fn(&Active)
	);

	let Attempt = Invocation::New::Fn(Active);

	Invocation::Check::Fn(&Attempt).unwrap();

	assert_eq!(
		Invocation::Text::Fn(
			&Invocation::Parse::Fn(&Invocation::Text::Fn(&Attempt)).unwrap()
		),
		Invocation::Text::Fn(&Attempt)
	);

	let Receipt = Receipt::New::Fn(
		Attempt,
		Outcome::ActivationOutcomeEnum::Completed,
		"digest",
	);

	Receipt::Check::Fn(&Receipt).unwrap();

	assert!(Receipt::Passed::Fn(&Receipt));

	assert_eq!(
		Receipt::Text::Fn(
			&Receipt::Parse::Fn(&Receipt::Text::Fn(&Receipt)).unwrap()
		),
		Receipt::Text::Fn(&Receipt)
	);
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
