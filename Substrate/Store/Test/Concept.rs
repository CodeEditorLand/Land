//! # LibraryStore::Test::Concept: organised concepts are self-sealing rows
//!
//! ## Contract
//!
//! - `Concept::Defaults()` MUST write at least 10 concepts, each sealed with a
//!   64-character `Set_Digest`.
//! - `Concept::For_Family(<Store>, <Family>)` MUST return the single concept
//!   row for that family (`Schedule` for `Schedule`).
//! - A concept whose definition was edited without resealing MUST be refused at
//!   write (mechanism: `Result`).
//! - A concept with a status outside the allowed set MUST be refused at write
//!   even when its digest is recomputed (mechanism: `Result`).
//! - `Concept::Fold(<Store>)` MUST fill every family gap so
//!   `Families_Without_Concept` returns empty; `Concept::Seal(<Store>)` MUST
//!   return a `Concept`/`concepts` freeze whose value equals the JSON of the
//!   current set digest.
//!
//! ## Limits
//!
//! - Covers only the default concepts and one tampered row; it does not
//!   enumerate every family or status.
//! - Scratch files are removed at the end of each test.
//!
//! Because: a concept row carries its own digest, so a tampered row cannot be
//! written back as valid.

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

use std::path::PathBuf;

use LibraryStore::Concept;

mod Support;

use Support::Scratch;

#[test]
fn the_default_concepts_are_organised_and_sealed() {
	let At = Scratch("defaults");

	Concept::Write(&At, &Concept::Defaults()).expect("write concepts");

	let All = Concept::Read(&At).expect("read concepts");

	assert!(All.len() >= 10);

	let Schedule = Concept::For_Family(&At, "Schedule").expect("by family");

	assert_eq!(Schedule.len(), 1);

	assert_eq!(Schedule[0].ID, "Schedule");

	let Digest = Concept::Set_Digest(&All);

	assert_eq!(Digest.len(), 64);

	let _ = std::fs::remove_file(&At);
}

#[test]
fn a_tampered_concept_breaks_the_seal() {
	let At = Scratch("seal");

	let mut Row = Concept::Defaults();

	let mut One = Row.remove(0);

	One.Definition.push_str(" (edited)");

	assert!(Concept::Write(&At, &[One]).is_err());

	let _ = std::fs::remove_file(&At);
}

#[test]
fn a_bad_status_is_refused() {
	let At = Scratch("status");

	let mut One = Concept::Defaults().remove(0);

	One.Status = "Maybe".to_string();

	One.Digest = Concept::Digest_For(&One);

	assert!(Concept::Write(&At, &[One]).is_err());

	let _ = std::fs::remove_file(&At);
}

#[test]
fn fold_covers_every_family_and_seal_freezes_the_set() {
	let At = Scratch("fold");

	Concept::Write(&At, &Concept::Defaults()).expect("write concepts");

	assert!(!Concept::Families_Without_Concept(&At).expect("gaps").is_empty());

	let Folded = Concept::Fold(&At).expect("fold");

	Concept::Write(&At, &Folded).expect("write folded concepts");

	assert!(
		Concept::Families_Without_Concept(&At).expect("gaps").is_empty(),
		"every family has a concept after fold"
	);

	let Seal = Concept::Seal(&At).expect("seal");

	assert_eq!(Seal.Kind, "Concept");

	assert_eq!(Seal.Target, "concepts");

	let Expected = serde_json::to_string(&Concept::Set_Digest(
		&Concept::Read(&At).expect("read"),
	))
	.expect("json");

	assert_eq!(Seal.Value, Expected);

	LibraryStore::Freeze::Write(&At, &[Seal]).expect("write concept freeze");

	let _ = std::fs::remove_file(&At);
}
