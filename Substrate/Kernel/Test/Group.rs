//! # Kernel::Test::Group: empty group, push, lookup and slice construction
//!
//! ## Contract
//!
//! - `Group::Empty()` MUST have `Count()` 0, `Is_Empty()` true and `At(0)`
//!   `None`.
//! - `Push(<Item>)` MUST increase the count and preserve insertion order;
//!   `At(<Index>)` MUST return `None` past the end (mechanism: `Option`).
//! - `Iter()` MUST yield items in insertion order.
//! - `From_Slice(<Slice>)` MUST contain every item and `Contains(&<Item>)` MUST
//!   match by equality.
//! - `New(<Items>)` MUST keep the given items.
//!
//! ## Limits
//!
//! - Tests only `u32` and string slices; it does not cover removal, sorting or
//!   large groups.
//!
//! Because: ordering and out-of-range lookup are the properties callers rely
//! on.
//!
//! Schema index: declares the test leaves under `Group/`; each leaf owns one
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

#[path = "Group/Contains_Finds_Equal_Items.rs"]
pub mod Contains_Finds_Equal_Items;

#[path = "Group/Empty_Group_Has_Count_Zero.rs"]
pub mod Empty_Group_Has_Count_Zero;

#[path = "Group/New_Keeps_The_Given_Items.rs"]
pub mod New_Keeps_The_Given_Items;

#[path = "Group/Push_Increases_Count_And_Preserves_Order.rs"]
pub mod Push_Increases_Count_And_Preserves_Order;
