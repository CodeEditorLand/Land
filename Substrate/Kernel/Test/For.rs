//! # Kernel::Test::For: a recursor bound to the fact it eliminates
//!
//! ## Contract
//!
//! - `For::New(<Recursor>, <Fact>)` MUST keep both fields unchanged.
//! - `Into_Parts()` MUST return `(<Recursor>, <Fact>)`.
//! - `Map(<Fn>)` MUST apply `<Fn>` to the fact and preserve the recursor.
//! - `Apply()` MUST equal `<Recursor as Recursor<Fact>>::Apply(<Fact>)`.
//! - A refusing recursor MUST return its refusal unchanged through `Apply`.
//!
//! ## Limits
//!
//! - Exercises only `Double` and `Refuse` recursors over `u32`; it does not
//!   cover recursors with environments or non-`Copy` facts.
//!
//! Because: the pair is the reified application, so the beta law and the
//! refusal passthrough are the two contracts that matter.
//!
//! Schema index: declares the test leaves under `For/` and the shared `Support`
//! fixture; each leaf owns one test.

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

#[path = "For/Apply_Equals_The_Recursor_On_The_Fact.rs"]
pub mod Apply_Equals_The_Recursor_On_The_Fact;

#[path = "For/Apply_Passes_A_Refusal_Through.rs"]
pub mod Apply_Passes_A_Refusal_Through;

#[path = "For/Into_Parts_Returns_Both.rs"]
pub mod Into_Parts_Returns_Both;

#[path = "For/Map_Preserves_The_Recursor.rs"]
pub mod Map_Preserves_The_Recursor;

#[path = "For/New_Keeps_Recursor_And_Fact.rs"]
pub mod New_Keeps_Recursor_And_Fact;

mod Support;
