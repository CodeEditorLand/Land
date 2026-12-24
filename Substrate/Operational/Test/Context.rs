//! # Operational::Test::Context: invocation context, scope restore and RNG
//!
//! ## Contract
//!
//! - `Type::Struct::Anonymous()` MUST clear every descriptive field and set
//!   `Seed` to zero; `Current::Fn()` outside any `With` MUST return
//!   `Anonymous`.
//! - `With::Fn(<Context>, <Work>)` MUST make `<Context>` current for `<Work>`,
//!   return `<Work>`'s result unchanged and restore the previous context
//!   afterwards, including when `<Work>` panics.
//! - The deterministic draw counter MUST start at zero inside each `With`
//!   scope, advance per `Random::Fn()` call, and be restored with the previous
//!   scope, including after a panic.
//! - `Random_At::Fn(<Seed>, <Draw>)` MUST be pure and distinct across seeds and
//!   draws; `Random::Fn()` MUST match `Random_At::Fn(<Seed>, <Draw>)` for the
//!   current context.
//! - `For_Lifecycle::Fn` MUST apply the sender/connection rules for `Init`,
//!   `Upgrade`, `Connected`, `Disconnected`, `Scheduled` and the unknown
//!   fallback.
//!
//! ## Limits
//!
//! - Thread-local scope only; no persistence or cross-thread sharing.
//! - The panic tests catch the unwind locally and do not inspect panic text.
//!
//! Because: reducers read the current context and deterministic seed, so
//! scope restoration and lifecycle sender rules are the boundary.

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

#[path = "Context/Anonymous_And_Current_Defaults_Are_Empty.rs"]
mod Anonymous_And_Current_Defaults_Are_Empty;

#[path = "Context/Draw_Counter_Resets_Per_Scope_And_Restores_After_Panic.rs"]
mod Draw_Counter_Resets_Per_Scope_And_Restores_After_Panic;

#[path = "Context/For_Lifecycle_Applies_Sender_And_Connection_Rules.rs"]
mod For_Lifecycle_Applies_Sender_And_Connection_Rules;

#[path = "Context/Named.rs"]
mod Named;

#[path = "Context/Nested_With_Restores_The_Outer_Context.rs"]
mod Nested_With_Restores_The_Outer_Context;

#[path = "Context/Random_At_Is_Pure_And_Random_Uses_The_Current_Seed.rs"]
mod Random_At_Is_Pure_And_Random_Uses_The_Current_Seed;

#[path = "Context/With_Restores_Context_After_Panic.rs"]
mod With_Restores_Context_After_Panic;

#[path = "Context/With_Sets_Context_Restores_And_Propagates_Result.rs"]
mod With_Sets_Context_Restores_And_Propagates_Result;
