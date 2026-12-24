//! # Connective::Test::Activation::Vocabulary_Names_Round_Trip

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
	for Each in Machine::All() {
		assert_eq!(Machine::Parse(Each.Name()), Some(Each));
	}

	for Each in State::All() {
		assert_eq!(State::Parse(Each.Name()), Some(Each));
	}

	for Each in Reason::All() {
		assert_eq!(Reason::Parse(Each.Name()), Some(Each));
	}

	for Each in Outcome::All() {
		assert_eq!(Outcome::Parse(Each.Name()), Some(Each));
	}

	assert_eq!(Outcome::Parse("Completed"), Some(Outcome::Completed));

	assert_eq!(Outcome::Parse("missing"), None);
}
