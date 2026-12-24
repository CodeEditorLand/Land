//! # Connective::Test::Activation::Parse_Refuses_Malformed_Records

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
	assert!(Activation::Parse("bad").is_none());

	assert!(Invocation::Parse("bad").is_none());

	assert!(Receipt::Parse("bad").is_none());

	assert!(Cue::Parse("bad").is_none());

	assert!(Guard::Parse("bad").is_none());
}
