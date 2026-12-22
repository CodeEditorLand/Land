//! # LibraryStore::Test::Machine: lifecycle transition rows and the pure reducers
//!
//! ## Contract
//!
//! - `Machine::Validate` MUST accept a complete transition row and MUST refuse
//!   an empty `Guard`, naming the transition (mechanism: `Result`).
//! - `Machine::Write`/`Read` MUST round-trip the transition rows.
//! - `Machine::Advance::Fn` MUST return the `To` state of the declared
//!   transition and MUST refuse an event with no transition by machine, state
//!   and event name (mechanism: `Result`); rows of another machine MUST NOT
//!   fire.
//! - `Machine::States::Fn` MUST return the sorted, deduplicated `From` and `To`
//!   states of one machine and MUST exclude another machine's states.
//!
//! ## Limits
//!
//! - Scratch store only; the authored `Defaults()` table is not pinned row by
//!   row.
//! - The reducers are pure lookups over explicit fixture rows; no store is
//!   opened.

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

use std::path::Path;

use LibraryStore::Machine;

#[path = "Machine/Advance.rs"]
mod Advance;

#[path = "Machine/States.rs"]
mod States;

mod Support;

use Support::Scratch;

/// One transition row of the machine table.
fn Row(
	Machine:&str,

	From:&str,

	Event:&str,

	To:&str,

	Guard:&str,
) -> Machine::Type {
	Machine::Type {
		Event:String::from(Event),

		From:String::from(From),

		Guard:String::from(Guard),

		Machine:String::from(Machine),

		To:String::from(To),
	}
}

#[test]
fn A_Complete_Transition_Is_Accepted_And_A_Missing_Guard_Is_Refused() {
	let Each = Row("Document", "Clean", "Edit", "Dirty", "Change");

	assert!(Machine::Validate(Path::new(""), &Each).is_ok());

	let mut Bad = Each.clone();

	Bad.Guard.clear();

	let Fault = Machine::Validate(Path::new(""), &Bad)
		.expect_err("empty guard refuses");

	assert!(
		Fault.contains("Document:Clean:Edit") && Fault.contains("no guard"),
		"the refusal names the transition and the missing guard: {Fault}"
	);
}

#[test]
fn Machine_Rows_Round_Trip_On_A_Scratch_Store() {
	let At = Scratch("machine");

	let Rows = vec![
		Row("Document", "Clean", "Edit", "Dirty", "Change"),
		Row("Document", "Dirty", "Save", "Clean", "Storage"),
	];

	let Count = Machine::Write(&At, &Rows).expect("writes machine rows");

	assert_eq!(Count, 2);

	let Read = Machine::Read(&At).expect("reads machine rows");

	assert_eq!(Read, Rows);

	let _ = std::fs::remove_file(&At);
}
