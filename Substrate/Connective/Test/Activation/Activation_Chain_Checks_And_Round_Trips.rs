//! # Connective::Test::Activation::Activation_Chain_Checks_And_Round_Trips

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
	let mut Active = Activation::New(
		Cue::New("build.cell", Machine::Build),
		Guard::New("allowed", true),
	);

	Active.Check().unwrap();

	assert!(!Active.Is_Active());

	Active.Transition(State::Active).unwrap();

	assert!(Active.Is_Active());

	assert_eq!(
		Activation::Parse(&Active.Text()).unwrap().Text(),
		Active.Text()
	);

	let Attempt = Invocation::New(Active);

	Attempt.Check().unwrap();

	assert_eq!(
		Invocation::Parse(&Attempt.Text()).unwrap().Text(),
		Attempt.Text()
	);

	let Receipt = Receipt::New(Attempt, Outcome::Completed, "digest");

	Receipt.Check().unwrap();

	assert!(Receipt.Passed());

	assert_eq!(Receipt::Parse(&Receipt.Text()).unwrap().Text(), Receipt.Text());
}
