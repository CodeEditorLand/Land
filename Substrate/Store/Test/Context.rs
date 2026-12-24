//! # LibraryStore::Test::Context: reducer context and lifecycle dispatch
//!
//! ## Contract
//!
//! - `Context::Current()` MUST return the anonymous context outside `With`.
//! - `Context::With(<Context>, <Fn>)` MUST set the current context for the
//!   scope, return `<Fn>`'s result and restore the previous context afterwards
//!   (mechanism: `Result`).
//! - `Reducer::Run_Lifecycle(<Store>, "Init")` MUST run registered `Init`
//!   reducers and write their rows; `"Connected"` with none registered MUST
//!   return an empty list.
//! - `Context::For_Lifecycle(<Phase>, <Owner>, <Connection>)` MUST set `Sender`
//!   and `Database` to `<Owner>`, keep `Connection` only for `Connected`, and
//!   leave it empty for `Init` and `Scheduled`.
//! - `Context::Random_At(<Seed>, <Index>)` MUST be deterministic per seed and
//!   index; `Context::Random()` MUST draw the first value for the current seed.
//!
//! ## Limits
//!
//! - Covers only the `Init`, `Connected` and `Scheduled` phases; other
//!   lifecycle names are not exercised.
//! - Scratch files are removed at the end of each test.
//!
//! Because: the context is scoped ambient state, so restoration and the
//! deterministic RNG are the invariants.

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

mod Support;

#[path = "Context/the_current_context_is_anonymous_outside_with.rs"]
pub mod the_current_context_is_anonymous_outside_with;

#[path = "Context/with_sets_the_current_context_for_the_scope.rs"]
pub mod with_sets_the_current_context_for_the_scope;

#[path = "Context/run_lifecycle_runs_the_registered_init_reducer.rs"]
pub mod run_lifecycle_runs_the_registered_init_reducer;

#[path = "Context/lifecycle_phases_have_sender_and_connection_rules.rs"]
pub mod lifecycle_phases_have_sender_and_connection_rules;

#[path = "Context/the_deterministic_rng_repeats_for_the_same_seed.rs"]
pub mod the_deterministic_rng_repeats_for_the_same_seed;
