//! # LibraryStore::Test::Rule: rule and probe validation and row round-trip
//!
//! ## Contract
//!
//! - `Rule::Validate::Fn` MUST accept a complete rule and MUST refuse a stale
//!   digest, unknown kind, wrong arity or empty `All` inputs (mechanism:
//!   `Result`).
//! - `Probe::Validate` MUST accept a complete probe and MUST refuse an empty
//!   tag (mechanism: `Result`).
//! - `Rule::Write`/`Read` and `Probe::Write`/`Read` MUST round-trip their rows.
//! - The `Apply` child covers the `Rule::Apply::Fn` fold, idempotence and
//!   refusal contract.
//!
//! ## Limits
//!
//! - Validation is exercised on fixed rows only; unknown kinds, wrong arity and
//!   tampered digests are checked for refusal, not exact wording.
//! - The fold's fixed budget and larger graphs are covered by the `Apply`
//!   child.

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

#[path = "Rule/Apply.rs"]
pub mod Apply;

#[path = "Rule/A_Complete_Rule_Is_Accepted.rs"]
pub mod A_Complete_Rule_Is_Accepted;

#[path = "Rule/A_Tampered_Digest_Is_Refused.rs"]
pub mod A_Tampered_Digest_Is_Refused;

#[path = "Rule/Unknown_Kind_And_Wrong_Arity_Are_Refused.rs"]
pub mod Unknown_Kind_And_Wrong_Arity_Are_Refused;

#[path = "Rule/Probe_Rows_Validate_And_Round_Trip.rs"]
pub mod Probe_Rows_Validate_And_Round_Trip;
