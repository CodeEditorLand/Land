//! # Eliminate::Test::Integration::MatchScrutinee: method-call and match initialisers inline
//!
//! ## Contract
//!
//! - `OptionBindingIntoMatchScrutinee` and `MatchArmWithEarlyReturnInlined`:
//!   assert a `let` bound to a method call or a `match` expression inlines into
//!   the following statement.
//! - `MUST` inline them when the read is evaluated first (mechanism:
//!   `assert_eliminates`).
//!
//! ## Limits
//!
//! - Proves only these two snippets; it does not prove the transform inlines
//!   every scrutinee elsewhere.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables
)]

//! Schema index: declares the test leaves under `MatchScrutinee/`; each leaf
//! owns one test.
#[path = "MatchScrutinee/OptionBindingIntoMatchScrutinee.rs"]
pub mod OptionBindingIntoMatchScrutinee;

#[path = "MatchScrutinee/MatchArmWithEarlyReturnInlined.rs"]
pub mod MatchArmWithEarlyReturnInlined;
