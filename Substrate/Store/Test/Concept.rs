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

mod Support;

#[path = "Concept/the_default_concepts_are_organised_and_sealed.rs"]
pub mod the_default_concepts_are_organised_and_sealed;

#[path = "Concept/a_tampered_concept_breaks_the_seal.rs"]
pub mod a_tampered_concept_breaks_the_seal;

#[path = "Concept/a_bad_status_is_refused.rs"]
pub mod a_bad_status_is_refused;

#[path = "Concept/fold_covers_every_family_and_seal_freezes_the_set.rs"]
pub mod fold_covers_every_family_and_seal_freezes_the_set;
