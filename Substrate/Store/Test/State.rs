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

mod Support;

#[path = "State/Apply.rs"]
pub mod Apply;

#[path = "State/Replay.rs"]
pub mod Replay;

#[path = "State/a_complete_state_is_accepted.rs"]
pub mod a_complete_state_is_accepted;

#[path = "State/an_empty_family_id_or_digest_is_refused.rs"]
pub mod an_empty_family_id_or_digest_is_refused;

#[path = "State/state_rows_round_trip.rs"]
pub mod state_rows_round_trip;
