//! # Pulse::Test::Round: ring bounds, watches, capture and spans
//!
//! ## Contract
//!
//! - `Ring::New(<Capacity>)` MUST hold at most `<Capacity>` entries, drop the
//!   oldest when full, increment `Dropped_Count()` and keep every entry valid
//!   via `Check()`.
//! - `Ring::Push(<Word>, <Fields>)` MUST clean field whitespace before storing.
//! - `Ring::Matching(&<Watch>)` MUST select entries by `Word` and/or `Contains`
//!   substring.
//! - `Capture::Record` MUST write through to a ring; `Null.Record` MUST drop
//!   the record; `Ring::Drain()` MUST empty the ring and return its entries.
//! - `Pulse::Capture` MUST add a cleaned entry that `Pulse::Drained()` returns
//!   once and clears (mechanism: drain semantics).
//! - `Span::New(<Name>, <Start>, <End>)` MUST report `Ticks()` as `End -
//!   Start`, `Live()` for a forward span and `Overlaps` for intersecting spans.
//! - `Entry::New(<Word>, <Fields>).Text()` MUST render a tab-separated line.
//!
//! ## Limits
//!
//! - `Pulse::Drained` reads a process-wide capture; tests run against that
//!   shared state and assume an empty start.
//! - Only fixed capacities and spans are covered; no clock or async timing is
//!   tested.
//!
//! Because: the ring is a bounded diagnostic window, so capacity and drop
//! accounting are the contract.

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

use Pulse::{Capture, Entry, Null, Ring, Span, Watch};
use Evidential::Word;

#[test]
fn Ring_Bounds_And_Cleans_Records() {
	let mut Each = Ring::New(2);

	Each.Push(Word::Note, &["one\ttwo"]);

	Each.Push(Word::Note, &["two"]);

	Each.Push(Word::Note, &["three"]);

	assert_eq!(Each.Len(), 2);

	assert_eq!(Each.Capacity(), 2);

	assert_eq!(Each.Dropped_Count(), 1);

	assert_eq!(Each.Entries[0].Field, vec!["two".to_string()]);

	assert_eq!(Each.Last().unwrap().Field, vec!["three".to_string()]);

	assert!(Each.Entries.iter().all(|One| One.Check().is_ok()));
}

#[test]
fn Watch_And_Matching_Select_Records() {
	let mut Each = Ring::New(4);

	Each.Push(Word::Done, &["build", "ok"]);

	Each.Push(Word::Fail, &["build", "edge"]);

	let ByWord = Watch { Contains:None, Word:Some(Word::Fail) };

	assert_eq!(Each.Matching(&ByWord).len(), 1);

	let ByText = Watch { Contains:Some("edge".to_string()), Word:None };

	assert_eq!(Each.Matching(&ByText).len(), 1);

	assert_eq!(Each.Matching(&ByText)[0].Word, Word::Fail);
}

#[test]
fn Capture_Trait_Writes_Through() {
	let mut Each = Ring::New(4);

	Capture::Record(&mut Each, Word::Note, &["one"]);

	assert_eq!(Each.Len(), 1);

	Null.Record(Word::Note, &["dropped"]);

	assert_eq!(Each.Drain().len(), 1);

	assert!(Each.Is_Empty());
}

#[test]
fn Process_Plane_Captures_And_Drains() {
	let _ = Pulse::Drained();

	Pulse::Capture(Word::Note, &["one\ttwo"]);

	let Drained = Pulse::Drained();

	assert_eq!(Drained.len(), 1);

	assert_eq!(Drained[0].Field, vec!["one two".to_string()]);

	assert!(Pulse::Drained().is_empty());
}

#[test]
fn Spans_Are_Pure_Ticks() {
	let One = Span::New("build", 10, 20);

	let Two = Span::New("test", 15, 25);

	let Three = Span::New("late", 30, 40);

	assert_eq!(One.Ticks(), 10);

	assert!(One.Live());

	assert!(One.Overlaps(&Two));

	assert!(!One.Overlaps(&Three));

	assert_eq!(Entry::New(Word::Done, &["a"]).Text(), "done\ta");
}
