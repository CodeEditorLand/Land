//! # Connective::Test::Activation::Cue_And_Guard_Round_Trip

#[test]
fn Fn() {
	let Cue = Cue::ActivationCue::New("build.cell", Machine::ActivationMachine::Build);

	assert_eq!(Cue::ActivationCue::Parse(&Cue.Text()), Some(Cue));

	let Guard = Guard::ActivationGuard::New("allowed", true);

	assert_eq!(Guard::ActivationGuard::Parse(&Guard.Text()), Some(Guard));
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
