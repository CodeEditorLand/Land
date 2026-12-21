//! # Store::Test::DocumentState: differential replay of edit, dirty, save, clean
//!
//! ## Contract
//!
//! - `State::Apply::Fn(<State>, <Delta>) -> Result` MUST advance the version, set
//!   the content digest to `AfterDigest` and set `Dirty` from `DirtyTo` when
//!   the delta is valid.
//! - `State::Apply::Fn` MUST refuse a delta whose `VersionFrom` does not match the
//!   current version and a delta whose `BeforeDigest` does not match the
//!   current content digest (mechanism: `Result`).
//! - `Delta::Validate` MUST refuse a delta that does not advance its version
//!   (mechanism: `Result`).
//! - `State::Replay::Fn(<Start>, <Steps>) -> Result` MUST derive one delta per step
//!   with chained versions, before/after digests and dirty flags, and return
//!   the final state with the same key.
//! - Every derived delta MUST pass `Delta::Validate`.
//!
//! ## Limits
//!
//! - Covers a single document key and two-step replay; it does not cover
//!   concurrent edits or multi-document stores.
//! - No store file is opened; only pure `State`/`Delta` functions are tested.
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

use Store::{Delta, State};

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

fn Step(
	From:i64,

	To:i64,

	Before:&str,

	After:&str,

	DirtyTo:bool,
) -> Delta::Type {
	Delta::Type {
		AfterDigest:String::from(After),

		BeforeDigest:String::from(Before),

		Changes:Vec::new(),

		DirtyFrom:false,

		DirtyTo,

		State:Start().Key(),

		VersionFrom:From,

		VersionTo:To,
	}
}

#[test]
fn replay_edit_dirty_save_clean() {
	let mut One = Start();

	// edit: v1 -> v2, content changes, dirty.
	let Edit = Step(1, 2, "d0", "d1", true);

	assert!(Delta::Validate(std::path::Path::new(""), &Edit).is_ok());

	One = State::Apply::Fn(&One, &Edit).expect("edit applies");

	assert_eq!((One.Version, One.Dirty), (2, true));

	assert_eq!(One.ContentDigest, "d1");

	// save: v2 -> v3, content unchanged, clean.
	let Save = Step(2, 3, "d1", "d1", false);

	One = State::Apply::Fn(&One, &Save).expect("save applies");

	assert_eq!((One.Version, One.Dirty), (3, false));

	assert_eq!(One.ContentDigest, "d1");

	// undo back to the saved text: clean again.
	let Undo = Step(3, 4, "d1", "d0", false);

	One = State::Apply::Fn(&One, &Undo).expect("undo applies");

	assert_eq!((One.Version, One.Dirty), (4, false));

	// A stale delta (from an older version) is refused, never applied.
	assert!(State::Apply::Fn(&One, &Step(2, 3, "d1", "d1", false)).is_err());

	// A delta with the wrong before-digest is refused.
	assert!(State::Apply::Fn(&One, &Step(4, 5, "zz", "d2", true)).is_err());
}

#[test]
fn a_delta_must_advance_its_version() {
	let Same = Step(1, 1, "d0", "d1", true);

	assert!(Delta::Validate(std::path::Path::new(""), &Same).is_err());
}

#[test]
fn replay_derives_the_delta_rows_and_final_state() {
	let Start = Start();

	let Steps = vec![
		State::Step::Struct {
			VersionTo:2,

			Changes:vec![Delta::Change {
				StartLine:0,

				StartColumn:0,

				EndLine:0,

				EndColumn:0,

				RangeLength:0,

				Text:String::from("x"),
			}],

			AfterDigest:String::from("d1"),

			Dirty:true,
		},
		State::Step::Struct {
			VersionTo:3,

			Changes:Vec::new(),

			AfterDigest:String::from("d1"),

			Dirty:false,
		},
	];

	let (End, Deltas) = State::Replay::Fn(&Start, &Steps).expect("replay succeeds");

	assert_eq!(Deltas.len(), 2);

	assert_eq!((Deltas[0].VersionFrom, Deltas[0].VersionTo), (1, 2));

	assert_eq!((Deltas[1].VersionFrom, Deltas[1].VersionTo), (2, 3));

	assert_eq!(Deltas[0].BeforeDigest, "d0");

	assert_eq!(Deltas[1].BeforeDigest, "d1");

	assert_eq!((Deltas[0].DirtyFrom, Deltas[0].DirtyTo), (false, true));

	assert_eq!((Deltas[1].DirtyFrom, Deltas[1].DirtyTo), (true, false));

	assert_eq!(End.Key(), Start.Key());

	assert_eq!((End.Version, End.Dirty), (3, false));

	assert_eq!(End.ContentDigest, "d1");

	for One in &Deltas {
		assert!(Delta::Validate(std::path::Path::new(""), One).is_ok());
	}
}
