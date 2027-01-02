//! # Connective::Test::Activation::Cue_And_Guard_Round_Trip: cue and guard round trip

#[test]
fn Fn() {
	let Cue = Cue::New::Fn("build.cell", Machine::ActivationMachine::Build);

	assert_eq!(Cue::Parse::Fn(&Cue::Text::Fn(&Cue)), Some(Cue));

	let Guard = Guard::New::Fn("allowed", true);

	assert_eq!(Guard::Parse::Fn(&Guard::Text::Fn(&Guard)), Some(Guard));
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
