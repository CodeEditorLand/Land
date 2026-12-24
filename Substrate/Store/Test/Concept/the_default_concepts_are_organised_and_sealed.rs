//! # LibraryStore::Test::Concept::the_default_concepts_are_organised_and_sealed: the default concepts are organised and sealed
//!
//! ## Contract
//!
//! - `Fn` pins the `the_default_concepts_are_organised_and_sealed` case as authored.

use std::path::PathBuf;
use LibraryStore::Knowledge::Concept;
use crate::Support::Shared::Scratch::Fn as Scratch;

#[test]
fn Fn() {
	let At = Scratch("defaults");

	Concept::Write(&At, &Concept::Defaults()).expect("write concepts");

	let All = Concept::Read(&At).expect("read concepts");

	assert!(All.len() >= 10);

	let Schedule = Concept::For_Family::Fn(&At, "Schedule").expect("by family");

	assert_eq!(Schedule.len(), 1);

	assert_eq!(Schedule[0].ID, "Schedule");

	let Digest = Concept::Set_Digest::Fn(&All);

	assert_eq!(Digest.len(), 64);

	let _ = std::fs::remove_file(&At);
}
