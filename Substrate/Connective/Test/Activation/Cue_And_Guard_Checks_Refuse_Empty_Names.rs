//! # Connective::Test::Activation::Cue_And_Guard_Checks_Refuse_Empty_Names

#[test]
fn Fn() {

	assert!(Cue::Struct::New("", Machine::Enum::Build).Check().is_err());

	assert!(
		Cue::Struct::New("build.cell", Machine::Enum::Build).Check().is_ok()
	);

	assert!(Guard::Struct::New("", true).Check().is_err());

	assert!(Guard::Struct::New("allowed", true).Check().is_ok());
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
