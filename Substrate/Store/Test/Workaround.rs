//! # LibraryStore::Test::Workaround: workaround row validation for fields, kind, status and regime tokens
//!
//! ## Contract
//!
//! - `Workaround::Validate(<Root>, <Row>)` MUST accept a complete row with a
//!   non-empty `Witness`, a known `Kind` (`Workaround`), a known `Status`
//!   (`Open`) and either no `Regime` or a valid `<Key>=<Value>` token.
//! - Refuses an empty `Witness`, an unknown `Kind`, an unknown `Status`, or a
//!   `Regime` token outside the declared key/value set (mechanism: `Result`
//!   from `Workaround::Validate`).
//!
//! ## Limits
//!
//! - Only the single complete fixture row and the four refusal classes are
//!   covered; other required fields are not cleared individually.
//! - The accepted regime vocabulary is represented by `TierIPC=Node`; the full
//!   token table is not asserted here.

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

#[path = "Workaround/A_Complete_Row_Is_Accepted.rs"]
pub mod A_Complete_Row_Is_Accepted;

#[path = "Workaround/Missing_Witness_Is_Refused.rs"]
pub mod Missing_Witness_Is_Refused;

#[path = "Workaround/Unknown_Regime_Token_Is_Refused.rs"]
pub mod Unknown_Regime_Token_Is_Refused;

#[path = "Workaround/Unknown_Kind_And_Status_Are_Refused.rs"]
pub mod Unknown_Kind_And_Status_Are_Refused;

#[path = "Workaround/Census_Excludes_Retired_Rows.rs"]
pub mod Census_Excludes_Retired_Rows;
