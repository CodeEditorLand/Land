//! # Connective::Test::Activation::Cue_And_Guard_Checks_Refuse_Empty_Names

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
	assert!(Cue::New("", Machine::Build).Check().is_err());

	assert!(Cue::New("build.cell", Machine::Build).Check().is_ok());

	assert!(Guard::New("", true).Check().is_err());

	assert!(Guard::New("allowed", true).Check().is_ok());
}
