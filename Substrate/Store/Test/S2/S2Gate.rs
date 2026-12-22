//! # LibraryStore::Test::S2Gate: closure checks over the S2 rows and the store read
//!
//! ## Contract
//!
//! - `S2::Gate::Check(<Shapes>, <Invocations>, <Sequences>, <Flows>,
//!   <Policies>)` MUST return no issues for the default rows.
//! - It MUST report an invocation naming an absent sequence, a sequence naming
//!   an absent invocation, a flow naming an absent sequence, a policy with a
//!   non-16-hex cell, and a flow whose cover disagrees with its path.
//! - `S2::Gate::Run(<At>)` MUST read the five S2 tables and MUST report a
//!   broken invocation from the stored rows.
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

use LibraryStore::S2;

#[path = "../Support.rs"]
mod Support;

use Support::Scratch;

#[test]
fn The_Default_S2_Rows_Are_Closed() {
	let Issues = S2::Gate::Check(
		&S2::Shape::Defaults(),
		&S2::Invocation::Defaults(),
		&S2::Sequence::Defaults(),
		&S2::Flow::Defaults(),
		&S2::Policy::Defaults(),
	);

	assert!(Issues.is_empty(), "defaults are closed: {Issues:?}");
}

#[test]
fn An_Absent_Sequence_Step_Flow_Or_Cell_Is_An_Issue() {
	let Mut_Invocation = S2::Invocation::Defaults().remove(0);

	let mut Invocation = Mut_Invocation.clone();

	Invocation.Sequence = String::from("S2Sequence/Missing");

	let Issues = S2::Gate::Check(
		&S2::Shape::Defaults(),
		&[Invocation],
		&S2::Sequence::Defaults(),
		&S2::Flow::Defaults(),
		&S2::Policy::Defaults(),
	);

	assert!(
		Issues.iter().any(|Each| Each.contains("absent sequence")),
		"an invocation naming an absent sequence is an issue: {Issues:?}"
	);

	let mut Sequence = S2::Sequence::Defaults().remove(0);

	Sequence.Steps = vec![String::from("Invocation/Missing")];

	let Issues = S2::Gate::Check(
		&S2::Shape::Defaults(),
		&S2::Invocation::Defaults(),
		&[Sequence],
		&S2::Flow::Defaults(),
		&S2::Policy::Defaults(),
	);

	assert!(
		Issues.iter().any(|Each| Each.contains("absent invocation")),
		"a sequence naming an absent invocation is an issue: {Issues:?}"
	);

	let mut Flow = S2::Flow::Defaults().remove(0);

	Flow.Steps = vec![String::from("S2Sequence/Missing")];

	let Issues = S2::Gate::Check(
		&S2::Shape::Defaults(),
		&S2::Invocation::Defaults(),
		&S2::Sequence::Defaults(),
		&[Flow],
		&S2::Policy::Defaults(),
	);

	assert!(
		Issues.iter().any(|Each| Each.contains("absent sequence")),
		"a flow naming an absent sequence is an issue: {Issues:?}"
	);

	let mut Policy = S2::Policy::Defaults().remove(0);

	Policy.Cell = String::from("not-a-cell");

	let Issues = S2::Gate::Check(
		&S2::Shape::Defaults(),
		&S2::Invocation::Defaults(),
		&S2::Sequence::Defaults(),
		&S2::Flow::Defaults(),
		&[Policy],
	);

	assert!(
		Issues.iter().any(|Each| Each.contains("16-hex key")),
		"a bad policy cell is an issue: {Issues:?}"
	);
}

#[test]
fn A_Stale_Cover_Is_An_Issue() {
	let mut Flow = S2::Flow::Defaults().remove(0);

	Flow.Region = String::new();

	let Issues = S2::Gate::Check(
		&S2::Shape::Defaults(),
		&S2::Invocation::Defaults(),
		&S2::Sequence::Defaults(),
		&[Flow],
		&S2::Policy::Defaults(),
	);

	assert!(
		Issues.iter().any(|Each| Each.contains("cover disagrees")),
		"a stale flow cover is an issue: {Issues:?}"
	);
}

#[test]
fn Run_Reads_The_Five_Tables_And_Reports() {
	let At = Scratch("s2-gate");

	S2::Shape::Write(&At, &S2::Shape::Defaults()).unwrap();

	S2::Invocation::Write(&At, &S2::Invocation::Defaults()).unwrap();

	S2::Sequence::Write(&At, &S2::Sequence::Defaults()).unwrap();

	S2::Flow::Write(&At, &S2::Flow::Defaults()).unwrap();

	S2::Policy::Write(&At, &S2::Policy::Defaults()).unwrap();

	assert!(S2::Gate::Run(&At).expect("reads the tables").is_empty());

	let mut Broken = S2::Invocation::Defaults().remove(0);

	Broken.ID = String::from("Invocation/Broken");

	Broken.Sequence = String::from("S2Sequence/Missing");

	Broken.Digest = S2::Invocation::Digest_For(&Broken);

	S2::Invocation::Write(&At, &[Broken]).unwrap();

	let Issues = S2::Gate::Run(&At).expect("reads the tables");

	assert!(
		Issues.iter().any(|Each| Each.contains("S2Sequence/Missing")),
		"the broken invocation is reported: {Issues:?}"
	);

	let _ = std::fs::remove_file(&At);
}
