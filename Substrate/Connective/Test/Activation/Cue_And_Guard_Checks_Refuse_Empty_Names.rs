//! # Connective::Test::Activation::Cue_And_Guard_Checks_Refuse_Empty_Names: cue and guard checks refuse empty names

#[test]
fn Fn() {
	assert!(
		Cue::Check::Fn(&Cue::New::Fn("", Machine::ActivationMachine::Build))
			.is_err()
	);

	assert!(
		Cue::Check::Fn(&Cue::New::Fn(
			"build.cell",
			Machine::ActivationMachine::Build
		))
		.is_ok()
	);

	assert!(Guard::Check::Fn(&Guard::New::Fn("", true)).is_err());

	assert!(Guard::Check::Fn(&Guard::New::Fn("allowed", true)).is_ok());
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
