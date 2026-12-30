//! # LibraryStore::Test::Concept::a_tampered_concept_breaks_the_seal: a tampered concept breaks the seal
//!
//! ## Contract
//!
//! - `Fn` pins the `a_tampered_concept_breaks_the_seal` case as authored.

#[test]
fn Fn() {

	let At = Scratch("seal");

	let mut Row = Concept::Defaults();

	let mut One = Row.remove(0);

	One.Definition.push_str(" (edited)");

	assert!(Concept::Write(&At, &[One]).is_err());

	let _ = std::fs::remove_file(&At);
}

use std::path::PathBuf;

use LibraryStore::Knowledge::Concept;

use crate::Support::Shared::Scratch::Fn as Scratch;
