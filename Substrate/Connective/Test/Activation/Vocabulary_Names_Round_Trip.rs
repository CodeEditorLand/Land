//! # Connective::Test::Activation::Vocabulary_Names_Round_Trip: vocabulary names round trip

#[test]
fn Fn() {
	for Each in Machine::All::Fn() {
		assert_eq!(Machine::Parse::Fn(Machine::Name::Fn(&Each)), Some(Each));
	}

	for Each in State::All::Fn() {
		assert_eq!(State::Parse::Fn(State::Name::Fn(&Each)), Some(Each));
	}

	for Each in Reason::All::Fn() {
		assert_eq!(Reason::Parse::Fn(Reason::Name::Fn(&Each)), Some(Each));
	}

	for Each in Outcome::All::Fn() {
		assert_eq!(Outcome::Parse::Fn(Outcome::Name::Fn(&Each)), Some(Each));
	}

	assert_eq!(
		Outcome::Parse::Fn("Completed"),
		Some(Outcome::ActivationOutcomeEnum::Completed)
	);

	assert_eq!(Outcome::Parse::Fn("missing"), None);

	assert_eq!(Machine::Parse::Fn("Build"), None);

	assert_eq!(State::Parse::Fn("Active"), None);

	assert_eq!(Reason::Parse::Fn("Allowed"), None);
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
