//! # LibraryStore::Test::Transition: transition candidates, matching and digest
//!
//! ## Contract
//!
//! - `Transition::Derive::Candidates(<Store>, <Family>)` MUST derive one row
//!   per member of the named state family for every event in the family's
//!   module, with `To: "Any"` and `Guard` equal to the event name.
//! - An unknown family MUST be refused naming it; a family whose module has no
//!   events MUST yield an empty list (mechanism: `Result`).
//! - `Transition::Next(<Rows>, <Surface>, <From>, <Event>)` MUST match the
//!   surface or `*`, the source kind and the event, and return `None` when no
//!   edge matches.
//! - `Transition::Digest_For(<Row>)` MUST seal the id, surface, endpoints,
//!   event and guard.
//!
//! ## Limits
//!
//! - Scratch store only; the provider state machine gate is covered by
//!   `Check::Run::Fn`, not here.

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

use LibraryStore::{Event, StateFamily, Transition};

mod Support;

use Support::Scratch;

fn Family(Name:&str, Module:&str, Members:&[&str]) -> StateFamily::Type {
	StateFamily::Type {
		Line:1,

		Members:Members.iter().map(|Each| String::from(*Each)).collect(),

		Module:String::from(Module),

		Name:String::from(Name),
	}
}

fn Event_Row(Module:&str, Name:&str) -> Event::Type {
	Event::Type {
		Line:2,

		Module:String::from(Module),

		Name:String::from(Name),

		Service:String::from("Doc"),

		Signature:String::from("run(): void"),
	}
}

#[test]
fn candidates_derive_one_row_per_member_for_module_events() {
	let At = Scratch("transition-derive");

	StateFamily::Write(
		&At,
		&[Family("DocumentState", "vs/doc.ts", &["Clean", "Dirty"])],
	)
	.expect("write state family");

	Event::Write(&At, &[Event_Row("vs/doc.ts", "Edit")]).expect("write event");

	let Rows = Transition::Derive::Candidates(&At, "DocumentState")
		.expect("derives candidates");

	assert_eq!(Rows.len(), 2);

	assert!(Rows.iter().all(|Each| {
		Each.Event == "Edit" && Each.Guard == "Edit" && Each.To == "Any"
	}));

	assert_eq!(
		Rows.iter().map(|Each| Each.From.as_str()).collect::<Vec<_>>(),
		vec!["Clean", "Dirty"]
	);

	let Fault = Transition::Derive::Candidates(&At, "Missing")
		.err()
		.expect("unknown family refuses");

	assert!(Fault.contains("Missing"), "the refusal names the family: {Fault}");

	let _ = std::fs::remove_file(&At);
}

#[test]
fn candidates_yield_nothing_for_a_family_without_events() {
	let At = Scratch("transition-empty");

	StateFamily::Write(&At, &[Family("QuietState", "vs/quiet.ts", &["Idle"])])
		.expect("write state family");

	let Rows = Transition::Derive::Candidates(&At, "QuietState")
		.expect("derives candidates");

	assert!(Rows.is_empty(), "no events in the module, no candidates");

	let _ = std::fs::remove_file(&At);
}

#[test]
fn next_matches_surface_or_wildcard_and_refuses_absent_edges() {
	let mut Row = Transition::Type {
		Derivation:String::from("test"),

		Digest:String::new(),

		Event:String::from("Fail"),

		From:String::from("Native"),

		Guard:String::new(),

		ID:String::from("Native-to-Emulated"),

		Surface:String::from("*"),

		To:String::from("Emulated"),
	};

	Row.Digest = Transition::Digest_For(&Row);

	let Rows = vec![Row];

	let Found = Transition::Next(&Rows, "api", "Native", "Fail")
		.expect("wildcard surface matches");

	assert_eq!(Found.To, "Emulated");

	assert!(Transition::Next(&Rows, "api", "Native", "Nope").is_none());

	assert!(Transition::Next(&Rows, "api", "Emulated", "Fail").is_none());
}
