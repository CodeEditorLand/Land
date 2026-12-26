//! # LibraryStore::Test::Concept::a_bad_status_is_refused: a bad status is refused
//!
//! ## Contract
//!
//! - `Fn` pins the `a_bad_status_is_refused` case as authored.

#[test]
fn Fn() {

	let At = Scratch("status");

	let mut One = Concept::Defaults().remove(0);

	One.Status = "Maybe".to_string();

	One.Digest = Concept::Digest_For::Fn(&One);

	assert!(Concept::Write(&At, &[One]).is_err());

	let _ = std::fs::remove_file(&At);
}

use std::path::PathBuf;

use LibraryStore::Knowledge::Concept;

use crate::Support::Shared::Scratch::Fn as Scratch;
