//! # LibraryStore::Test::Transition::candidates_yield_nothing_for_a_family_without_events: candidates yield nothing for a family without events
//!
//! ## Contract
//!
//! - `Fn` pins the `candidates_yield_nothing_for_a_family_without_events` case
//!   as authored.

#[test]
fn Fn() {

	let At = Scratch("transition-empty");

	StateFamily::Write(&At, &[Family("QuietState", "vs/quiet.ts", &["Idle"])])
		.expect("write state family");

	assert!(
		Transition::Derive::Candidates::Fn(&At, "QuietState")
			.expect("derives candidates")
			.is_empty(),

		"no events in the module, no candidates"
	);

	let _ = std::fs::remove_file(&At);
}

use LibraryStore::Lifecycle::{Event, StateFamily, Transition};

use crate::Support::{
	Lifecycle::Transition::Family::Fn as Family,
	Shared::Scratch::Fn as Scratch,
};
