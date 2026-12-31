//! # Connective::Test::Activation::Receipt_Passed_Only_For_Completed

#[test]
fn Fn() {
	let Attempt = Invocation::ActivationInvocation::New(Activation::ActivationActivation::New(
		Cue::ActivationCue::New("build.cell", Machine::ActivationMachine::Build),
		Guard::ActivationGuard::New("allowed", true),
	));

	assert!(
		Receipt::ActivationReceipt::New(Attempt.clone(), Outcome::ActivationOutcomeEnum::Completed, "ok")
			.Passed()
	);

	assert!(
		!Receipt::ActivationReceipt::New(Attempt.clone(), Outcome::ActivationOutcomeEnum::Refused, "no")
			.Passed()
	);

	assert!(
		!Receipt::ActivationReceipt::New(Attempt, Outcome::ActivationOutcomeEnum::Failed, "err").Passed()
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
