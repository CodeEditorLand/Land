//! # Connective::Test::Activation::State_Transitions_Are_Checked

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
	assert!(State::Idle.Can_Transition(State::Ready));

	assert!(State::Ready.Can_Transition(State::Active));

	assert!(!State::Idle.Can_Transition(State::Active));

	assert!(State::Active.Can_Transition(State::Suspended));

	assert!(State::Suspended.Can_Transition(State::Active));

	assert!(!State::Stopped.Can_Transition(State::Active));

	let mut Active = Activation::New(
		Cue::New("build.cell", Machine::Build),
		Guard::New("blocked", false),
	);

	assert!(Active.Transition(State::Active).is_err());

	Active.Transition(State::Ready).unwrap();

	Active.Transition(State::Active).unwrap();
}
