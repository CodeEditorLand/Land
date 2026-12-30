//! # Connective::Test::Activation::Receipt_Passed_Only_For_Completed

#[test]
fn Fn() {

	let Attempt = Invocation::Struct::New(Activation::Struct::New(
		Cue::Struct::New("build.cell", Machine::Enum::Build),

		Guard::Struct::New("allowed", true),
	));

	assert!(
		Receipt::Struct::New(Attempt.clone(), Outcome::Enum::Completed, "ok")
			.Passed()
	);

	assert!(
		!Receipt::Struct::New(Attempt.clone(), Outcome::Enum::Refused, "no")
			.Passed()
	);

	assert!(
		!Receipt::Struct::New(Attempt, Outcome::Enum::Failed, "err").Passed()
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
