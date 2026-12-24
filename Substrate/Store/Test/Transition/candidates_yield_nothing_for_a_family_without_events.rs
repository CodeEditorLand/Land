//! # LibraryStore::Test::Transition::candidates_yield_nothing_for_a_family_without_events: candidates yield nothing for a family without events
//!
//! ## Contract
//!
//! - `Fn` pins the `candidates_yield_nothing_for_a_family_without_events` case as authored.

use LibraryStore::Lifecycle::Event;
use LibraryStore::Lifecycle::StateFamily;
use LibraryStore::Lifecycle::Transition;
use crate::Support::Shared::Scratch::Fn as Scratch;
use crate::Support::Lifecycle::Transition::Family::Fn as Family;

#[test]
fn Fn() {
	let At = Scratch("transition-empty");

	StateFamily::Write(&At, &[Family("QuietState", "vs/quiet.ts", &["Idle"])])
		.expect("write state family");

	let Rows = Transition::Derive::Candidates::Fn(&At, "QuietState")
		.expect("derives candidates");

	assert!(Rows.is_empty(), "no events in the module, no candidates");

	let _ = std::fs::remove_file(&At);
}
