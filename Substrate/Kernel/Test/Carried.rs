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
//!
//! Schema index: declares the test leaves under `Carried/`; each leaf owns one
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

#[path = "Carried/Into_Parts_Returns_Both.rs"]
pub mod Into_Parts_Returns_Both;

#[path = "Carried/Map_Preserves_The_Identity.rs"]
pub mod Map_Preserves_The_Identity;

#[path = "Carried/New_Keeps_Identity_And_Item.rs"]
pub mod New_Keeps_Identity_And_Item;

#[path = "Carried/Reidentify_Updates_The_Identity_From_The_Item.rs"]
pub mod Reidentify_Updates_The_Identity_From_The_Item;

#[path = "Carried/Verify_Refuses_A_Stale_Identity.rs"]
pub mod Verify_Refuses_A_Stale_Identity;
