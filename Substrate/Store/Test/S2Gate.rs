//! # Store::Test::S2Gate: closure checks over the S2 rows and the store read
//!
//! ## Contract
//!
//! - `S2Gate::Check(<Shapes>, <Invocations>, <Sequences>, <Flows>, <Policies>)`
//!   MUST return no issues for the default rows.
//! - It MUST report an invocation naming an absent sequence, a sequence naming
//!   an absent invocation, a flow naming an absent sequence, a policy with a
//!   non-16-hex cell, and a flow whose cover disagrees with its path.
//! - `S2Gate::Run(<At>)` MUST read the five S2 tables and MUST report a broken
//!   invocation from the stored rows.
//! - Refuses a run when the store or one of the five tables cannot be read
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Issues are checked by substring; other closure failures and combined issue
//!   ordering are not covered.
//! - All rows derive from defaults with one field mutated at a time.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use Store::{S2Flow, S2Gate, S2Invocation, S2Policy, S2Sequence, S2Shape};

mod Support;

use Support::Scratch;

#[test]
fn The_Default_S2_Rows_Are_Closed() {
	let Issues = S2Gate::Check(
		&S2Shape::Defaults(),
		&S2Invocation::Defaults(),
		&S2Sequence::Defaults(),
		&S2Flow::Defaults(),
		&S2Policy::Defaults(),
	);

	assert!(Issues.is_empty(), "defaults are closed: {Issues:?}");
}

#[test]
fn An_Absent_Sequence_Step_Flow_Or_Cell_Is_An_Issue() {
	let Mut_Invocation = S2Invocation::Defaults().remove(0);

	let mut Invocation = Mut_Invocation.clone();

	Invocation.Sequence = String::from("S2Sequence/Missing");

	let Issues = S2Gate::Check(
		&S2Shape::Defaults(),
		&[Invocation],
		&S2Sequence::Defaults(),
		&S2Flow::Defaults(),
		&S2Policy::Defaults(),
	);

	assert!(
		Issues.iter().any(|Each| Each.contains("absent sequence")),
		"an invocation naming an absent sequence is an issue: {Issues:?}"
	);

	let mut Sequence = S2Sequence::Defaults().remove(0);

	Sequence.Steps = vec![String::from("Invocation/Missing")];

	let Issues = S2Gate::Check(
		&S2Shape::Defaults(),
		&S2Invocation::Defaults(),
		&[Sequence],
		&S2Flow::Defaults(),
		&S2Policy::Defaults(),
	);

	assert!(
		Issues.iter().any(|Each| Each.contains("absent invocation")),
		"a sequence naming an absent invocation is an issue: {Issues:?}"
	);

	let mut Flow = S2Flow::Defaults().remove(0);

	Flow.Steps = vec![String::from("S2Sequence/Missing")];

	let Issues = S2Gate::Check(
		&S2Shape::Defaults(),
		&S2Invocation::Defaults(),
		&S2Sequence::Defaults(),
		&[Flow],
		&S2Policy::Defaults(),
	);

	assert!(
		Issues.iter().any(|Each| Each.contains("absent sequence")),
		"a flow naming an absent sequence is an issue: {Issues:?}"
	);

	let mut Policy = S2Policy::Defaults().remove(0);

	Policy.Cell = String::from("not-a-cell");

	let Issues = S2Gate::Check(
		&S2Shape::Defaults(),
		&S2Invocation::Defaults(),
		&S2Sequence::Defaults(),
		&S2Flow::Defaults(),
		&[Policy],
	);

	assert!(
		Issues.iter().any(|Each| Each.contains("16-hex key")),
		"a bad policy cell is an issue: {Issues:?}"
	);
}

#[test]
fn A_Stale_Cover_Is_An_Issue() {
	let mut Flow = S2Flow::Defaults().remove(0);

	Flow.Region = String::new();

	let Issues = S2Gate::Check(
		&S2Shape::Defaults(),
		&S2Invocation::Defaults(),
		&S2Sequence::Defaults(),
		&[Flow],
		&S2Policy::Defaults(),
	);

	assert!(
		Issues.iter().any(|Each| Each.contains("cover disagrees")),
		"a stale flow cover is an issue: {Issues:?}"
	);
}

#[test]
fn Run_Reads_The_Five_Tables_And_Reports() {
	let At = Scratch("s2-gate");

	S2Shape::Write(&At, &S2Shape::Defaults()).unwrap();

	S2Invocation::Write(&At, &S2Invocation::Defaults()).unwrap();

	S2Sequence::Write(&At, &S2Sequence::Defaults()).unwrap();

	S2Flow::Write(&At, &S2Flow::Defaults()).unwrap();

	S2Policy::Write(&At, &S2Policy::Defaults()).unwrap();

	assert!(S2Gate::Run(&At).expect("reads the tables").is_empty());

	let mut Broken = S2Invocation::Defaults().remove(0);

	Broken.Id = String::from("Invocation/Broken");

	Broken.Sequence = String::from("S2Sequence/Missing");

	Broken.Digest = S2Invocation::Digest_For(&Broken);

	S2Invocation::Write(&At, &[Broken]).unwrap();

	let Issues = S2Gate::Run(&At).expect("reads the tables");

	assert!(
		Issues.iter().any(|Each| Each.contains("S2Sequence/Missing")),
		"the broken invocation is reported: {Issues:?}"
	);

	let _ = std::fs::remove_file(&At);
}
