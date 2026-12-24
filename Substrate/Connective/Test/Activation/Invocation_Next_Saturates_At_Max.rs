//! # Connective::Test::Activation::Invocation_Next_Saturates_At_Max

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
	let First = Invocation::New(Activation::New(
		Cue::New("build.cell", Machine::Build),
		Guard::New("allowed", true),
	));

	assert_eq!(First.Attempt, 1);

	let Second = First.Next();

	assert_eq!(Second.Attempt, 2);

	assert_eq!(
		Invocation { Activation:Second.Activation.clone(), Attempt:u32::MAX }
			.Next()
			.Attempt,
		u32::MAX
	);
}
