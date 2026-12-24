//! # Kernel::Test::Algebra: `Algebra` fold and `Coalgebra` unfold over `Shape`
//!
//! ## Contract
//!
//! - `Count::Fold(<Shape>) -> usize` MUST map `Shape::Empty` to 0, `Shape::One`
//!   to 1 and `Shape::Many(<N>)` to `<N>`.
//! - `Arity::Unfold(<usize>) -> Shape` MUST map 0 to `Shape::Empty`, 1 to
//!   `Shape::One` and `<N>` to `Shape::Many(<N>)`.
//! - `Fold(Unfold(<N>))` MUST equal `<N>` for `N` in `0..5`.
//! - `Fold` MUST be pure: repeated calls on the same input MUST return the same
//!   value.
//!
//! ## Limits
//!
//! - Exercises only `Shape` and `usize`; it does not prove laws for other
//!   algebras or coalgebras.
//! - `Fold(Unfold(<N>))` is checked for `N < 5` only; larger values are not
//!   exercised.
//!
//! Because: `Algebra` and `Coalgebra` are exercised through minimal test
//! implementations so the trait contract is pinned without a production owner.
//!
//! Schema index: declares the test leaves under `Algebra/` and the shared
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

#[path = "Algebra/Algebra_And_Coalgebra_Are_Pure.rs"]
pub mod Algebra_And_Coalgebra_Are_Pure;

#[path = "Algebra/Algebra_And_Coalgebra_Round_Trip_Shape.rs"]
pub mod Algebra_And_Coalgebra_Round_Trip_Shape;

#[path = "Algebra/Algebra_Folds_Shape_To_Count.rs"]
pub mod Algebra_Folds_Shape_To_Count;

#[path = "Algebra/Coalgebra_Unfolds_Count_To_Shape.rs"]
pub mod Coalgebra_Unfolds_Count_To_Shape;

mod Support;
