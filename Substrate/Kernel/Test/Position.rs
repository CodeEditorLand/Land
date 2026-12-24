//! # Kernel::Test::Position: cursor arithmetic, bounds and forward distance
//!
//! ## Contract
//!
//! - `Position::New(<Index>)` MUST store `<Index>`; `Index()` MUST return it
//!   and `Is_Start()` MUST be true only for 0.
//! - `Next()` MUST step up by one and `Previous()` MUST step down by one;
//!   `Previous()` at 0 MUST be `None` and `Next()` at `usize::MAX` MUST be
//!   `None`.
//! - `Offset(<Delta>)` MUST add positive or negative deltas and MUST refuse a
//!   result below 0 or above `usize::MAX` with `None` (mechanism: `Option`).
//! - `Distance(<Other>)` MUST return `Some(Other - Self)` when `Other >= Self`
//!   and `None` otherwise (mechanism: `Option`).
//!
//! ## Limits
//!
//! - The tests do not cover `Position` values above `usize::MAX - 1` beyond the
//!   single `Next()` boundary case.
//! - The tests assume a `usize` of at least 64 bits for the boundary constants.
//!
//! Because: the checked bounds are the whole point of the type, so both sides
//! of every boundary are pinned here.
//!
//! Schema index: declares the test leaves under `Position/`; each leaf owns one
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

#[path = "Position/Distance_Is_Forward_Only.rs"]
pub mod Distance_Is_Forward_Only;

#[path = "Position/New_And_Index_Round_Trip.rs"]
pub mod New_And_Index_Round_Trip;

#[path = "Position/Next_And_Previous_Step_One.rs"]
pub mod Next_And_Previous_Step_One;

#[path = "Position/Offset_Handles_Both_Directions_And_Bounds.rs"]
pub mod Offset_Handles_Both_Directions_And_Bounds;

#[path = "Position/Start_Is_Zero.rs"]
pub mod Start_Is_Zero;
