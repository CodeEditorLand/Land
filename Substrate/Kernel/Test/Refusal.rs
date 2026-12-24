//! # Kernel::Test::Refusal: refusal kind names, rendering and empty detail
//!
//! ## Contract
//!
//! - `Kind::Name()` MUST return the lowercase names `missing`, `invalid`,
//!   `conflict` and `unsupported`.
//! - `Refusal::New(<Kind>, <Detail>)` MUST keep both the kind and the detail.
//! - `Text()` MUST render as `<Kind>: <Detail>`; an empty detail MUST render as
//!   `<Kind>: ` with the trailing space.
//! - `Is_Empty()` MUST be true exactly when the detail is the empty string.
//!
//! ## Limits
//!
//! - The tests do not cover `Display`/`Debug` output or serialisation of a
//!   refusal.
//! - Only the four declared kinds are exercised; adding a variant must extend
//!   this file.
//!
//! Because: the string forms are a public wire contract, so their exact
//! spelling and whitespace are asserted.
//!
//! Schema index: declares the test leaves under `Refusal/`; each leaf owns one
//! test.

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

#[path = "Refusal/Empty_Detail_Is_Reported.rs"]
pub mod Empty_Detail_Is_Reported;

#[path = "Refusal/Kind_Names_Are_Stable_Lowercase.rs"]
pub mod Kind_Names_Are_Stable_Lowercase;

#[path = "Refusal/New_Keeps_Kind_And_Detail.rs"]
pub mod New_Keeps_Kind_And_Detail;

#[path = "Refusal/Text_Renders_Kind_Colon_Detail.rs"]
pub mod Text_Renders_Kind_Colon_Detail;
