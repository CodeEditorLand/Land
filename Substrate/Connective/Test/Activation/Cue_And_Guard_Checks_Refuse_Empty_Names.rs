//! # Connective::Test::Activation::Cue_And_Guard_Checks_Refuse_Empty_Names

#[test]
fn Fn() {
	assert!(Cue::ActivationCue::New("", Machine::ActivationMachine::Build).Check().is_err());

	assert!(
		Cue::ActivationCue::New("build.cell", Machine::ActivationMachine::Build).Check().is_ok()
	);

	assert!(Guard::ActivationGuard::New("", true).Check().is_err());

	assert!(Guard::ActivationGuard::New("allowed", true).Check().is_ok());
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
