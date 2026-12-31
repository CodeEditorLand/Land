//! # Connective::Test::Activation::Vocabulary_Names_Round_Trip

#[test]
fn Fn() {
	for Each in Machine::ActivationMachine::All() {
		assert_eq!(Machine::ActivationMachine::Parse(Each.Name()), Some(Each));
	}

	for Each in State::ActivationStateEnum::All() {
		assert_eq!(State::ActivationStateEnum::Parse(Each.Name()), Some(Each));
	}

	for Each in Reason::ActivationReason::All() {
		assert_eq!(Reason::ActivationReason::Parse(Each.Name()), Some(Each));
	}

	for Each in Outcome::ActivationOutcomeEnum::All() {
		assert_eq!(Outcome::ActivationOutcomeEnum::Parse(Each.Name()), Some(Each));
	}

	assert_eq!(
		Outcome::ActivationOutcomeEnum::Parse("Completed"),
		Some(Outcome::ActivationOutcomeEnum::Completed)
	);

	assert_eq!(Outcome::ActivationOutcomeEnum::Parse("missing"), None);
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
