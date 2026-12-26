//! # Connective::Test::Activation::State_Transitions_Are_Checked

#[test]
fn Fn() {

	assert!(State::Enum::Idle.Can_Transition(State::Enum::Ready));

	assert!(State::Enum::Ready.Can_Transition(State::Enum::Active));

	assert!(!State::Enum::Idle.Can_Transition(State::Enum::Active));

	assert!(State::Enum::Active.Can_Transition(State::Enum::Suspended));

	assert!(State::Enum::Suspended.Can_Transition(State::Enum::Active));

	assert!(!State::Enum::Stopped.Can_Transition(State::Enum::Active));

	let mut Active = Activation::Struct::New(
		Cue::Struct::New("build.cell", Machine::Enum::Build),

		Guard::Struct::New("blocked", false),
	);

	assert!(Active.Transition(State::Enum::Active).is_err());

	Active.Transition(State::Enum::Ready).unwrap();

	Active.Transition(State::Enum::Active).unwrap();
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
