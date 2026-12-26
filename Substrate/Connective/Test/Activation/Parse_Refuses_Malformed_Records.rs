//! # Connective::Test::Activation::Parse_Refuses_Malformed_Records

#[test]
fn Fn() {

	assert!(Activation::Struct::Parse("bad").is_none());

	assert!(Invocation::Struct::Parse("bad").is_none());

	assert!(Receipt::Struct::Parse("bad").is_none());

	assert!(Cue::Struct::Parse("bad").is_none());

	assert!(Guard::Struct::Parse("bad").is_none());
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
