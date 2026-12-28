//! # Connective::Test::Activation::Invocation_Next_Saturates_At_Max

#[test]
fn Fn() {

	let First = Invocation::Struct::New(Activation::Struct::New(
		Cue::Struct::New("build.cell", Machine::Enum::Build),

		Guard::Struct::New("allowed", true),
	));

	assert_eq!(First.Attempt, 1);

	let Second = First.Next();

	assert_eq!(Second.Attempt, 2);

	assert_eq!(
		Invocation::Struct {
			Activation:Second.Activation.clone(),
			Attempt:u32::MAX
		}
		.Next()
		.Attempt,

		u32::MAX
	);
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
