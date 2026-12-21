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

use Kernel::Recursor::Recursor;

struct Double;

impl Recursor<u32> for Double {
	type Out = u32;

	fn Apply(&self, Fact:u32) -> u32 { Fact * 2 }
}

struct Refuse;

impl Recursor<u32> for Refuse {
	type Out = Result<u32, String>;

	fn Apply(&self, Fact:u32) -> Result<u32, String> {
		Err(format!("refused {Fact}"))
	}
}

#[test]
fn apply_returns_the_recursor_result() {
	assert_eq!(Double.Apply(3), 6);

	assert_eq!(Refuse.Apply(3), Err(String::from("refused 3")));
}

#[test]
fn apply_is_pure() {
	assert_eq!(Double.Apply(7), Double.Apply(7));

	assert_eq!(Refuse.Apply(7), Refuse.Apply(7));
}
