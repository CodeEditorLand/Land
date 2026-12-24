//! # LibraryStore::Test::IPCDispatch: the Route table emitted as a dispatch match
//!
//! ## Contract
//!
//! - `Emit::Route_Dispatch(<Routes>, <Capabilities>)` MUST emit a `pub fn
//!   Dispatch(Command: &str)` match containing every `Routed` route, with
//!   capability-gated arms under their `cfg`.
//! - A `Stub` route MUST NOT produce a dispatch arm.
//! - The emitted text MUST be deterministic for identical rows.
//! - Refuses a route naming an unknown capability (mechanism: `Result` from
//!   `Emit::Route_Dispatch`).
//!
//! ## Limits
//!
//! - Assertions are substring checks against the default routes and
//!   capabilities; the emitted Rust is not compiled.
//! - Only one unknown-capability refusal is exercised.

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

#[path = "IPCDispatch/routed_routes_become_dispatch_arms.rs"]
pub mod routed_routes_become_dispatch_arms;

#[path = "IPCDispatch/a_route_with_an_unknown_capability_is_refused.rs"]
pub mod a_route_with_an_unknown_capability_is_refused;
