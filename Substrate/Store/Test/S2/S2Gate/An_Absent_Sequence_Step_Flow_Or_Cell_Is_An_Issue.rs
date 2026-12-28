//! # LibraryStore::Test::S2Gate::An_Absent_Sequence_Step_Flow_Or_Cell_Is_An_Issue: An Absent Sequence Step Flow Or Cell Is An Issue
//!
//! ## Contract
//!
//! - `Fn` pins the `An_Absent_Sequence_Step_Flow_Or_Cell_Is_An_Issue` case as
//!   authored.

#[test]
fn Fn() {

	let Mut_Invocation = S2::Family::Invocation::Defaults().remove(0);

	let mut Invocation = Mut_Invocation.clone();

	Invocation.Sequence = String::from("S2Sequence/Missing");

	let Issues = S2::Address::Gate::Check::Fn(
		&S2::Family::Shape::Defaults(),

		&[Invocation],

		&S2::Family::Sequence::Defaults(),

		&S2::Family::Flow::Defaults(),

		&S2::Family::Policy::Defaults(),
	);

	assert!(
		Issues.iter().any(|Each| Each.contains("absent sequence")),

		"an invocation naming an absent sequence is an issue: {Issues:?}"
	);

	let mut Sequence = S2::Family::Sequence::Defaults().remove(0);

	Sequence.Steps = vec![String::from("Invocation/Missing")];

	let Issues = S2::Address::Gate::Check::Fn(
		&S2::Family::Shape::Defaults(),

		&S2::Family::Invocation::Defaults(),

		&[Sequence],

		&S2::Family::Flow::Defaults(),

		&S2::Family::Policy::Defaults(),
	);

	assert!(
		Issues.iter().any(|Each| Each.contains("absent invocation")),

		"a sequence naming an absent invocation is an issue: {Issues:?}"
	);

	let mut Flow = S2::Family::Flow::Defaults().remove(0);

	Flow.Steps = vec![String::from("S2Sequence/Missing")];

	let Issues = S2::Address::Gate::Check::Fn(
		&S2::Family::Shape::Defaults(),

		&S2::Family::Invocation::Defaults(),

		&S2::Family::Sequence::Defaults(),

		&[Flow],

		&S2::Family::Policy::Defaults(),
	);

	assert!(
		Issues.iter().any(|Each| Each.contains("absent sequence")),

		"a flow naming an absent sequence is an issue: {Issues:?}"
	);

	let mut Policy = S2::Family::Policy::Defaults().remove(0);

	Policy.Cell = String::from("not-a-cell");

	let Issues = S2::Address::Gate::Check::Fn(
		&S2::Family::Shape::Defaults(),

		&S2::Family::Invocation::Defaults(),

		&S2::Family::Sequence::Defaults(),

		&S2::Family::Flow::Defaults(),

		&[Policy],
	);

	assert!(
		Issues.iter().any(|Each| Each.contains("16-hex key")),

		"a bad policy cell is an issue: {Issues:?}"
	);
}

use LibraryStore::Inventory::S2;

use crate::Support::Shared::Scratch::Fn as Scratch;
