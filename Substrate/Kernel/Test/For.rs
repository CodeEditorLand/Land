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

use Kernel::For::For;
use Kernel::Recursor::Recursor;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Double;

impl Recursor<u32> for Double {
	type Out = u32;

	fn Apply(&self, Fact:u32) -> u32 { Fact * 2 }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Refuse;

impl Recursor<u32> for Refuse {
	type Out = Result<u32, String>;

	fn Apply(&self, Fact:u32) -> Result<u32, String> {
		Err(format!("refused {Fact}"))
	}
}

#[test]
fn new_keeps_recursor_and_fact() {
	let One = For::New(Double, 3u32);

	assert_eq!(One.Recursor, Double);

	assert_eq!(One.Fact, 3);
}

#[test]
fn into_parts_returns_both() {
	let (Recursor, Fact) = For::New(Double, 3u32).Into_Parts();

	assert_eq!(Recursor, Double);

	assert_eq!(Fact, 3);
}

#[test]
fn map_preserves_the_recursor() {
	let Mapped = For::New(Double, 3u32).Map(|Each| Each + 1);

	assert_eq!(Mapped.Recursor, Double);

	assert_eq!(Mapped.Fact, 4);

	assert_eq!(Mapped.Apply(), 8);
}

#[test]
fn apply_equals_the_recursor_on_the_fact() {
	assert_eq!(For::New(Double, 3u32).Apply(), Double.Apply(3));
}

#[test]
fn apply_passes_a_refusal_through() {
	assert_eq!(
		For::New(Refuse, 3u32).Apply(),

		Err(String::from("refused 3"))
	);
}
