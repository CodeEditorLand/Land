//! # Connective::Test::Activation::Cue_And_Guard_Round_Trip

#[test]
fn Fn() {

	let Cue = Cue::Struct::New("build.cell", Machine::Enum::Build);

	assert_eq!(Cue::Struct::Parse(&Cue.Text()), Some(Cue));

	let Guard = Guard::Struct::New("allowed", true);

	assert_eq!(Guard::Struct::Parse(&Guard.Text()), Some(Guard));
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
