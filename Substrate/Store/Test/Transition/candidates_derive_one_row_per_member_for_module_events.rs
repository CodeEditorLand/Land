//! # LibraryStore::Test::Transition::candidates_derive_one_row_per_member_for_module_events: candidates derive one row per member for module events
//!
//! ## Contract
//!
//! - `Fn` pins the `candidates_derive_one_row_per_member_for_module_events` case as authored.

use LibraryStore::Lifecycle::Event;
use LibraryStore::Lifecycle::StateFamily;
use LibraryStore::Lifecycle::Transition;
use crate::Support::Shared::Scratch::Fn as Scratch;
use crate::Support::Lifecycle::Transition::Family::Fn as Family;
use crate::Support::Lifecycle::Transition::Event_Row::Fn as Event_Row;

#[test]
fn Fn() {
	let At = Scratch("transition-derive");

	StateFamily::Write(
		&At,
		&[Family("DocumentState", "vs/doc.ts", &["Clean", "Dirty"])],
	)
	.expect("write state family");

	Event::Write(&At, &[Event_Row("vs/doc.ts", "Edit")]).expect("write event");

	let Rows = Transition::Derive::Candidates::Fn(&At, "DocumentState")
		.expect("derives candidates");

	assert_eq!(Rows.len(), 2);

	assert!(Rows.iter().all(|Each| {
		Each.Event == "Edit" && Each.Guard == "Edit" && Each.To == "Any"
	}));

	assert_eq!(
		Rows.iter().map(|Each| Each.From.as_str()).collect::<Vec<_>>(),
		vec!["Clean", "Dirty"]
	);

	let Fault = Transition::Derive::Candidates::Fn(&At, "Missing")
		.err()
		.expect("unknown family refuses");

	assert!(Fault.contains("Missing"), "the refusal names the family: {Fault}");

	let _ = std::fs::remove_file(&At);
}
