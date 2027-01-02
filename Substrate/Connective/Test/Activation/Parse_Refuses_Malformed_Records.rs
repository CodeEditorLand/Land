//! # Connective::Test::Activation::Parse_Refuses_Malformed_Records: parse refuses malformed records

#[test]
fn Fn() {
	assert!(Activation::Parse::Fn("bad").is_none());

	assert!(Invocation::Parse::Fn("bad").is_none());

	assert!(Receipt::Parse::Fn("bad").is_none());

	assert!(Cue::Parse::Fn("bad").is_none());

	assert!(Guard::Parse::Fn("bad").is_none());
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
