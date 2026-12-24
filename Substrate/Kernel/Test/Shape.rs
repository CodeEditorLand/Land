//! # Kernel::Test::Shape: count mapping, predicates and saturating addition
//!
//! ## Contract
//!
//! - `Shape::New(<Count>)` MUST map 0 to `Empty`, 1 to `One` and `<N>` to
//!   `Many(<N>)`.
//! - `Count()` MUST return 0, 1 and `<N>` for those variants respectively.
//! - `Is_Empty()` MUST be true only for `Empty`; `Is_Single()` MUST be true
//!   only for `One`.
//! - `Add(<Other>)` MUST sum counts; a sum above `usize::MAX` MUST saturate at
//!   `usize::MAX`.
//!
//! ## Limits
//!
//! - Only counts 0, 1, 2, 3, 9 and `usize::MAX` are exercised; arbitrary counts
//!   are not enumerated.
//! - No subtraction, iteration or ordering behaviour is covered.
//!
//! Because: saturating addition and the zero/one/many encoding are the
//! invariants downstream folds depend on.
//!
//! Schema index: declares the test leaves under `Shape/`; each leaf owns one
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

#[path = "Shape/Add_Sums_And_Saturates.rs"]
pub mod Add_Sums_And_Saturates;

#[path = "Shape/Count_Round_Trips.rs"]
pub mod Count_Round_Trips;

#[path = "Shape/Empty_And_Single_Predicates.rs"]
pub mod Empty_And_Single_Predicates;

#[path = "Shape/New_Maps_Counts_To_Shapes.rs"]
pub mod New_Maps_Counts_To_Shapes;
