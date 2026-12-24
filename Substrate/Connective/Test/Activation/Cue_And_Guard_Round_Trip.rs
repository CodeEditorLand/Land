//! # Connective::Test::Activation::Cue_And_Guard_Round_Trip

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
	let Cue = Cue::New("build.cell", Machine::Build);

	assert_eq!(Cue::Parse(&Cue.Text()), Some(Cue));

	let Guard = Guard::New("allowed", true);

	assert_eq!(Guard::Parse(&Guard.Text()), Some(Guard));
}
