//! # LibraryStore::Test::State::Apply: apply one delta to a state
//!
//! ## Contract
//!
//! - `State::Apply::Fn(<State>, <Delta>) -> Result` MUST advance the version,
//!   set the content digest to `AfterDigest` and set `Dirty` from `DirtyTo`
//!   when the delta is valid.
//! - `State::Apply::Fn` MUST refuse a delta for another state, a stale version
//!   and a mismatched before-digest (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Covers a single document key; it does not cover concurrent edits or
//!   multi-document stores.
//! - No store file is opened; only pure `State`/`Delta` functions are tested.

use LibraryStore::{Delta, State};

use super::Start;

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
fn apply_refuses_a_delta_for_another_state() {

	let One = Start();

	let mut Other = Step(1, 2, "d0", "d1", true);

	Other.State = String::from("Document/file:///test/b.txt");

	assert!(State::Apply::Fn(&One, &Other).is_err());
}
