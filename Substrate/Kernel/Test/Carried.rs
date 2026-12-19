//! # Kernel::Test::Carried: identity-carrying pair, map, verify and reidentify
//!
//! ## Contract
//!
//! - `Carried::New(<Identity>, <Item>)` MUST keep both fields unchanged.
//! - `Map(<Fn>)` MUST apply `<Fn>` to the item and MUST preserve the identity.
//! - `Into_Parts()` MUST return `(Identity, Item)`.
//! - `Verify(<Fn>)` MUST be true only when `<Fn>(&Item)` equals the stored
//!   identity.
//! - `Reidentify(<Fn>)` MUST set the identity to `<Fn>(&Item)` and keep the
//!   item; the result MUST pass `Verify(<Fn>)`.
//!
//! ## Limits
//!
//! - Tests only `u32` and `String` identities and items; it does not cover
//!   `Eq`/`Hash` behaviour or identity mismatches beyond `Verify`.
//!
//! Because: the identity must remain tied to the item across transformations,
//! so `Verify` is the guard.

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

use Kernel::Carried::Carried;

#[test]
fn new_keeps_identity_and_item() {
	let One = Carried::New(String::from("id"), 2u32);

	assert_eq!(One.Identity, "id");

	assert_eq!(One.Item, 2);
}

#[test]
fn map_preserves_the_identity() {
	let One = Carried::New(String::from("id"), 2u32);

	let Doubled = One.Map(|Each| Each * 2);

	assert_eq!(Doubled.Identity, "id");

	assert_eq!(Doubled.Item, 4);
}

#[test]
fn into_parts_returns_both() {
	let One = Carried::New(7u32, String::from("value"));

	let (Identity, Item) = One.Into_Parts();

	assert_eq!(Identity, 7);

	assert_eq!(Item, "value");
}

#[test]
fn verify_refuses_a_stale_identity() {
	let One = Carried::New(2u32, 2u32);

	assert!(One.Verify(|Each| *Each));

	assert!(!One.Verify(|Each| *Each + 1));
}

#[test]
fn reidentify_updates_the_identity_from_the_item() {
	let One = Carried::New(2u32, 3u32);

	let Fresh = One.Reidentify(|Each| *Each * 2);

	assert_eq!(Fresh.Identity, 6);

	assert_eq!(Fresh.Item, 3);

	assert!(Fresh.Verify(|Each| *Each * 2));
}
