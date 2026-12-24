//! # LibraryStore::Test::State::Apply::replay_edit_dirty_save_clean: replay edit dirty save clean
//!
//! ## Contract
//!
//! - `Fn` pins the `replay_edit_dirty_save_clean` case as authored.

#[test]
fn Fn() {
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

use LibraryStore::Lifecycle::Delta;
use LibraryStore::Lifecycle::State;
use crate::Support::Lifecycle::State::Start::Fn as Start;
use crate::Support::Lifecycle::State::Step::Fn as Step;
