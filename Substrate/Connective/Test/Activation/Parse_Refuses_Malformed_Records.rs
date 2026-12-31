//! # Connective::Test::Activation::Parse_Refuses_Malformed_Records

#[test]
fn Fn() {
	assert!(Activation::ActivationActivation::Parse("bad").is_none());

	assert!(Invocation::ActivationInvocation::Parse("bad").is_none());

	assert!(Receipt::ActivationReceipt::Parse("bad").is_none());

	assert!(Cue::ActivationCue::Parse("bad").is_none());

	assert!(Guard::ActivationGuard::Parse("bad").is_none());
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
