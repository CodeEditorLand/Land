//! # Connective::Test::Activation::State_Transitions_Are_Checked: state transitions are checked

#[test]
fn Fn() {
	assert!(State::Can_Transition::Fn(
		State::ActivationStateEnum::Idle,
		State::ActivationStateEnum::Ready
	));

	assert!(State::Can_Transition::Fn(
		State::ActivationStateEnum::Ready,
		State::ActivationStateEnum::Active
	));

	assert!(!State::Can_Transition::Fn(
		State::ActivationStateEnum::Idle,
		State::ActivationStateEnum::Active
	));

	assert!(State::Can_Transition::Fn(
		State::ActivationStateEnum::Active,
		State::ActivationStateEnum::Suspended
	));

	assert!(State::Can_Transition::Fn(
		State::ActivationStateEnum::Suspended,
		State::ActivationStateEnum::Active
	));

	assert!(!State::Can_Transition::Fn(
		State::ActivationStateEnum::Stopped,
		State::ActivationStateEnum::Active
	));

	let mut Active = Activation::New::Fn(
		Cue::New::Fn("build.cell", Machine::ActivationMachine::Build),
		Guard::New::Fn("blocked", false),
	);

	assert!(
		Activation::Transition::Fn(
			&mut Active,
			State::ActivationStateEnum::Active
		)
		.is_err()
	);

	Activation::Transition::Fn(&mut Active, State::ActivationStateEnum::Ready)
		.unwrap();

	Activation::Transition::Fn(&mut Active, State::ActivationStateEnum::Active)
		.unwrap();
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
