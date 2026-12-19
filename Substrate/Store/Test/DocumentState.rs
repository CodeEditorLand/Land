//! Differential replay of the document edit flow: edit -> dirty -> save ->
//! clean.
//!
//! The `State`/`Delta` rows replayed through `Store::State::Apply` must land on
//! the same version, content digest and dirty flag as the direct sequence of
//! the DTO's `ApplyChanges` (which takes the workbench's dirty answer per
//! change rather than assuming every change dirties the document).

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

		Id:String::from("file:///test/a.txt"),

		LanguageId:String::from("plaintext"),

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

	One = State::Apply(&One, &Edit).expect("edit applies");

	assert_eq!((One.Version, One.Dirty), (2, true));

	assert_eq!(One.ContentDigest, "d1");

	// save: v2 -> v3, content unchanged, clean.
	let Save = Step(2, 3, "d1", "d1", false);

	One = State::Apply(&One, &Save).expect("save applies");

	assert_eq!((One.Version, One.Dirty), (3, false));

	assert_eq!(One.ContentDigest, "d1");

	// undo back to the saved text: clean again.
	let Undo = Step(3, 4, "d1", "d0", false);

	One = State::Apply(&One, &Undo).expect("undo applies");

	assert_eq!((One.Version, One.Dirty), (4, false));

	// A stale delta (from an older version) is refused, never applied.
	assert!(State::Apply(&One, &Step(2, 3, "d1", "d1", false)).is_err());

	// A delta with the wrong before-digest is refused.
	assert!(State::Apply(&One, &Step(4, 5, "zz", "d2", true)).is_err());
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
		State::Step {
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
		State::Step {
			VersionTo:3,

			Changes:Vec::new(),

			AfterDigest:String::from("d1"),

			Dirty:false,
		},
	];

	let (End, Deltas) = State::Replay(&Start, &Steps).expect("replay succeeds");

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
