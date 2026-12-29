//! # LibraryStore::Test::Provider: provider and transition validation, edge lookup and swallow rules
//!
//! ## Contract
//!
//! - `Provider::Defaults()` MUST be empty (the provider rows are derived by
//!   `Maintain::Derive::Provider` from `Common::Route::Swallow`) and
//!   `Transition::Defaults()` MUST validate; `Provider::Validate` MUST refuse
//!   unknown kind/state, an `Emulated` provider without a mock, or stale
//!   digest, and `Transition::Validate` MUST refuse unknown states, self-edges
//!   or stale digest (mechanism: `Result`).
//! - `Transition::Next(<Rows>, <Surface>, <From>, <Condition>)` MUST return the
//!   matching edge and `None` when no edge applies.
//! - `Provider::Swallow_Rules(<Providers>)` MUST map active provider kinds to
//!   their rules and MUST ignore retired providers. The emitted
//!   `Swallow/<pattern>` policy rows live in the generated DispatchGraph
//!   (`Element/Mountain/Configuration/Generated/Transport/DispatchGraph.rs`),
//!   emitted by `Maintain.Codegen.Transport` and consumed by
//!   `Element/Mountain/Configuration/Source/Shim/SwallowMap.rs`, not by this
//!   crate.
//! - `Provider::Write`/`Read` and `Transition::Write`/`Read` MUST round-trip
//!   the defaults.
//!
//! ## Limits
//!
//! - Only synthetic provider rows and one surface/condition lookup are
//!   exercised; the derived swallow policy is pinned in
//!   `Maintain::Test::Knowledge::ExtractorEnvironment`.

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

#[path = "Provider/The_Default_Providers_And_Transitions_Validate.rs"]
pub mod The_Default_Providers_And_Transitions_Validate;

#[path = "Provider/Provider_Refuses_Bad_Kind_State_Mock_And_Digest.rs"]
pub mod Provider_Refuses_Bad_Kind_State_Mock_And_Digest;

#[path = "Provider/Transition_Refuses_Bad_Kinds_Self_Edge_And_Digest.rs"]
pub mod Transition_Refuses_Bad_Kinds_Self_Edge_And_Digest;

#[path = "Provider/Next_Finds_The_Declared_Edge_For_A_Surface.rs"]
pub mod Next_Finds_The_Declared_Edge_For_A_Surface;

#[path = "Provider/Swallow_Rules_Map_Each_Active_Provider_Kind.rs"]
pub mod Swallow_Rules_Map_Each_Active_Provider_Kind;

#[path = "Provider/Provider_And_Transition_Round_Trip.rs"]
pub mod Provider_And_Transition_Round_Trip;
