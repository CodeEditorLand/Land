//! # Connective::Test::Activation::Receipt_Passed_Only_For_Completed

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
	let Attempt = Invocation::New(Activation::New(
		Cue::New("build.cell", Machine::Build),
		Guard::New("allowed", true),
	));

	assert!(Receipt::New(Attempt.clone(), Outcome::Completed, "ok").Passed());

	assert!(!Receipt::New(Attempt.clone(), Outcome::Refused, "no").Passed());

	assert!(!Receipt::New(Attempt, Outcome::Failed, "err").Passed());
}
