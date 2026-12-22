//! # LibraryStore::Test::State: state validation, round-trip, apply and replay
//!
//! ## Contract
//!
//! - `State::Validate` MUST accept a complete state and MUST refuse an empty
//!   `Family`, `ID` or `ContentDigest` (mechanism: `Result`).
//! - `State::Write`/`Read` MUST round-trip their rows.
//! - The `Apply` child covers `State::Apply::Fn` advancing the version, content
//!   digest and dirty flag, and refusing a wrong state, stale version or wrong
//!   before-digest.
//! - The `Replay` child covers `State::Replay::Fn` deriving delta rows and the
//!   final state, and `Delta::Validate` refusing a non-advancing delta.
//!
//! ## Limits
//!
//! - Covers a single document key and two-step replay; it does not cover
//!   concurrent edits or multi-document stores.
//! - The factory tests open a scratch store; `Apply` and `Replay` are pure and
//!   open none.
//!
//! Because: replay and direct application must agree, so stale or mismatched
//! deltas must be refused rather than applied.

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

use LibraryStore::State;

mod Support;

#[path = "State/Apply.rs"]
mod Apply;

#[path = "State/Replay.rs"]
mod Replay;

use Support::Scratch;

fn Start() -> State::Type {
	State::Type {
		ContentDigest:String::from("d0"),

		Dirty:false,

		Encoding:String::from("utf8"),

		Family:String::from("Document"),

		ID:String::from("file:///test/a.txt"),

		LanguageID:String::from("plaintext"),

		Orphaned:false,

		Readonly:false,

		Version:1,
	}
}

#[test]
fn a_complete_state_is_accepted() {
	let Each = Start();

	assert!(State::Validate(Path::new(""), &Each).is_ok());
}

#[test]
fn an_empty_family_id_or_digest_is_refused() {
	let mut Each = Start();

	Each.Family.clear();

	assert!(State::Validate(Path::new(""), &Each).is_err());

	let mut Each = Start();

	Each.ID.clear();

	assert!(State::Validate(Path::new(""), &Each).is_err());

	let mut Each = Start();

	Each.ContentDigest.clear();

	assert!(State::Validate(Path::new(""), &Each).is_err());
}

#[test]
fn state_rows_round_trip() {
	let At = Scratch("state");

	let Each = Start();

	State::Write(&At, &[Each.clone()]).expect("writes states");

	assert_eq!(State::Read(&At).expect("reads states"), vec![Each]);

	let _ = std::fs::remove_file(&At);
}
