//! # Pulse::Test::Round::Process_Plane_Captures_And_Drains: process-wide capture
//!
//! ## Contract
//!
//! - `Capture::Fn::Fn` MUST add a cleaned entry that `Capture::Drain::Fn()`
//!   returns once and clears (mechanism: drain semantics).
//!
//! ## Limits
//!
//! - Reads a process-wide capture; tests run against that shared state and
//!   assume an empty start.

#[test]
fn Fn() {

	let _ = Pulse::Capture::Drain::Fn();

	Pulse::Capture::Fn::Fn(Word::Note, &["one\ttwo"]);

	let Drained = Pulse::Capture::Drain::Fn();

	assert_eq!(Drained.len(), 1);

	assert_eq!(Drained[0].Body.Fields, vec!["one two".to_string()]);

	assert!(Pulse::Capture::Drain::Fn().is_empty());
}

use Evidential::Record::Word::Enum::RecordWord as Word;
