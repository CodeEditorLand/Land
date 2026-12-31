//! # Connective::Test::Activation::State_Transitions_Are_Checked

#[test]
fn Fn() {
	assert!(State::ActivationStateEnum::Idle.Can_Transition(State::ActivationStateEnum::Ready));

	assert!(State::ActivationStateEnum::Ready.Can_Transition(State::ActivationStateEnum::Active));

	assert!(!State::ActivationStateEnum::Idle.Can_Transition(State::ActivationStateEnum::Active));

	assert!(State::ActivationStateEnum::Active.Can_Transition(State::ActivationStateEnum::Suspended));

	assert!(State::ActivationStateEnum::Suspended.Can_Transition(State::ActivationStateEnum::Active));

	assert!(!State::ActivationStateEnum::Stopped.Can_Transition(State::ActivationStateEnum::Active));

	let mut Active = Activation::ActivationActivation::New(
		Cue::ActivationCue::New("build.cell", Machine::ActivationMachine::Build),
		Guard::ActivationGuard::New("blocked", false),
	);

	assert!(Active.Transition(State::ActivationStateEnum::Active).is_err());

	Active.Transition(State::ActivationStateEnum::Ready).unwrap();

	Active.Transition(State::ActivationStateEnum::Active).unwrap();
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
