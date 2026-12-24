//! # Composite::Test::Provider: qualification and provider validation tests
//!
//! ## Contract
//!
//! - `Qualification::Check()` MUST accept a known `<Division>/<Operation>` with
//!   non-empty evidence and MUST refuse an unknown division or operation, a
//!   bare division without an operation, and empty evidence (mechanism:
//!   `Result`).
//! - `Qualification::Parse(<Text>)` MUST round-trip `Text()` and preserve the
//!   digest.
//! - `Provider::Check()` MUST refuse a default (unqualified) qualification, a
//!   qualification for a different operation, and an empty implementation
//!   (mechanism: `Result`); `Is_Qualified()` MUST be false for the default.
//! - `Provider::Parse(<Text>)` MUST round-trip `Text()` and preserve the
//!   digest.
//! - `Providers_Qualified(<Slice>) -> Result` MUST accept a list of distinct
//!   qualified providers and MUST refuse duplicates and any unqualified entry.
//!
//! ## Limits
//!
//! - Tests use a handful of fixed division/operation names; arbitrary provider
//!   identifiers are not enumerated.
//! - No store or I/O is exercised.
//!
//! Because: a provider is only admissible when its qualification names the same
//! operation it claims.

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

//! Schema index: declares the test leaves under `Provider/`; each leaf owns one
//! test.
#[path = "Provider/Qualification_Checks_Division_Operation_And_Evidence.rs"]
pub mod Qualification_Checks_Division_Operation_And_Evidence;

#[path = "Provider/Provider_Requires_A_Matching_Qualification.rs"]
pub mod Provider_Requires_A_Matching_Qualification;

#[path = "Provider/Providers_Qualified_Rejects_Duplicates_And_Unqualified.rs"]
pub mod Providers_Qualified_Rejects_Duplicates_And_Unqualified;
