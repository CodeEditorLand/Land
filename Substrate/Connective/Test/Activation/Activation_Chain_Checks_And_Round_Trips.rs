//! # Connective::Test::Activation::Activation_Chain_Checks_And_Round_Trips

#[test]
fn Fn() {
	let mut Active = Activation::ActivationActivation::New(
		Cue::ActivationCue::New("build.cell", Machine::ActivationMachine::Build),
		Guard::ActivationGuard::New("allowed", true),
	);

	Active.Check().unwrap();

	assert!(!Active.Is_Active());

	Active.Transition(State::ActivationStateEnum::Active).unwrap();

	assert!(Active.Is_Active());

	assert_eq!(
		Activation::ActivationActivation::Parse(&Active.Text()).unwrap().Text(),
		Active.Text()
	);

	let Attempt = Invocation::ActivationInvocation::New(Active);

	Attempt.Check().unwrap();

	assert_eq!(
		Invocation::ActivationInvocation::Parse(&Attempt.Text()).unwrap().Text(),
		Attempt.Text()
	);

	let Receipt =
		Receipt::ActivationReceipt::New(Attempt, Outcome::ActivationOutcomeEnum::Completed, "digest");

	Receipt.Check().unwrap();

	assert!(Receipt.Passed());

	assert_eq!(
		Receipt::ActivationReceipt::Parse(&Receipt.Text()).unwrap().Text(),
		Receipt.Text()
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
