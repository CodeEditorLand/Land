//! # Connective::Test::Activation::Invocation_Next_Saturates_At_Max: invocation next saturates at max

#[test]
fn Fn() {
	let First = Invocation::New::Fn(Activation::New::Fn(
		Cue::New::Fn("build.cell", Machine::ActivationMachine::Build),
		Guard::New::Fn("allowed", true),
	));

	assert_eq!(First.Body.Attempt, 1);

	let Second = Invocation::Next::Fn(&First);

	assert_eq!(Second.Body.Attempt, 2);

	let mut Max = Second.clone();

	Max.Body.Attempt = u32::MAX;

	assert_eq!(Invocation::Next::Fn(&Max).Body.Attempt, u32::MAX);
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
