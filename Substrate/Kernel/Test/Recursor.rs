//! # Kernel::Test::Recursor: a recursor applied to a fact
//!
//! ## Contract
//!
//! - `Recursor<Fact>::Apply(<Fact>) -> <Out>` MUST return the recursor's result
//!   for the fact.
//! - `Apply` MUST be pure: repeated calls on the same input MUST return the
//!   same value.
//! - A refusing recursor MUST return its refusal in `<Out>` unchanged.
//!
//! ## Limits
//!
//! - Exercises only two minimal recursors (`u32` and `Result`); it does not
//!   cover stateful or allocating recursors.
//!
//! Because: the trait is exercised through minimal implementations so the
//! contract is pinned without a production owner.
//!
//! Schema index: declares the test leaves under `Recursor/` and the shared
//! `Support` fixture; each leaf owns one test.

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

#[path = "Recursor/Apply_Is_Pure.rs"]
pub mod Apply_Is_Pure;

#[path = "Recursor/Apply_Returns_The_Recursor_Result.rs"]
pub mod Apply_Returns_The_Recursor_Result;

mod Support;
