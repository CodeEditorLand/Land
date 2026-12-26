//! # Connective::Test::Activation::Activation_Chain_Checks_And_Round_Trips

#[test]
fn Fn() {

	let mut Active = Activation::Struct::New(
		Cue::Struct::New("build.cell", Machine::Enum::Build),

		Guard::Struct::New("allowed", true),
	);

	Active.Check().unwrap();

	assert!(!Active.Is_Active());

	Active.Transition(State::Enum::Active).unwrap();

	assert!(Active.Is_Active());

	assert_eq!(
		Activation::Struct::Parse(&Active.Text()).unwrap().Text(),

		Active.Text()
	);

	let Attempt = Invocation::Struct::New(Active);

	Attempt.Check().unwrap();

	assert_eq!(
		Invocation::Struct::Parse(&Attempt.Text()).unwrap().Text(),

		Attempt.Text()
	);

	let Receipt =
		Receipt::Struct::New(Attempt, Outcome::Enum::Completed, "digest");

	Receipt.Check().unwrap();

	assert!(Receipt.Passed());

	assert_eq!(
		Receipt::Struct::Parse(&Receipt.Text()).unwrap().Text(),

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
