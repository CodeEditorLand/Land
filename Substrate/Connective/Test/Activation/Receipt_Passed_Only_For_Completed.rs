//! # Connective::Test::Activation::Receipt_Passed_Only_For_Completed: receipt passed only for completed

#[test]
fn Fn() {
	let Attempt = Invocation::New::Fn(Activation::New::Fn(
		Cue::New::Fn("build.cell", Machine::ActivationMachine::Build),
		Guard::New::Fn("allowed", true),
	));

	assert!(Receipt::Passed::Fn(&Receipt::New::Fn(
		Attempt.clone(),
		Outcome::ActivationOutcomeEnum::Completed,
		"ok"
	)));

	assert!(!Receipt::Passed::Fn(&Receipt::New::Fn(
		Attempt.clone(),
		Outcome::ActivationOutcomeEnum::Refused,
		"no"
	)));

	assert!(!Receipt::Passed::Fn(&Receipt::New::Fn(
		Attempt,
		Outcome::ActivationOutcomeEnum::Failed,
		"err"
	)));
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
