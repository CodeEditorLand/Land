//! # Connective::Test::Activation::Vocabulary_Names_Round_Trip

#[test]
fn Fn() {

	for Each in Machine::Enum::All() {
		assert_eq!(Machine::Enum::Parse(Each.Name()), Some(Each));
	}

	for Each in State::Enum::All() {
		assert_eq!(State::Enum::Parse(Each.Name()), Some(Each));
	}

	for Each in Reason::Enum::All() {
		assert_eq!(Reason::Enum::Parse(Each.Name()), Some(Each));
	}

	for Each in Outcome::Enum::All() {
		assert_eq!(Outcome::Enum::Parse(Each.Name()), Some(Each));
	}

	assert_eq!(
		Outcome::Enum::Parse("Completed"),

		Some(Outcome::Enum::Completed)
	);

	assert_eq!(Outcome::Enum::Parse("missing"), None);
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
