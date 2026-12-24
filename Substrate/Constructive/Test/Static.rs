//! # Constructive::Test::Static: rail reduction and emitter output
//!
//! ## Contract
//!
//! - `Rail::Reduce(<Capabilities>, <Compositions>, <Routes>, <Composition>,
//!   <Extra>)` MUST mark `Capability/CommandRelay` and `Route/a.b` as `On`, and
//!   `Capability/Window` and `Route/c.d` as `Off` for the fixture composition.
//! - `Emit::Cfg_Flags_From(<Rails>, <Subscriptions>)` MUST emit a check-cfg and
//!   a `rustc-cfg` for an `On` capability and MUST emit no `rustc-cfg` for an
//!   `Off` capability.
//! - `Emit::Route_Registration_For(<Rails>, <Routes>, <Capabilities>)` MUST be
//!   deterministic, MUST contain the routed commands, handlers and the
//!   capability table name, and MUST refuse a route naming an unknown
//!   capability (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Uses fixed capability, composition, route and subscription fixtures; it
//!   does not cover other compositions or rail kinds.
//! - No generated code is compiled; only its text is asserted.
//!
//! Because: the Build environment reduces rails once and both emitters must
//! read that single reduced source.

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

//! Schema index: declares the test leaves under `Static/`; each leaf owns one
//! test.

#[path = "Static/the_rails_reduce_and_the_emitters_follow.rs"]
pub mod the_rails_reduce_and_the_emitters_follow;

#[path = "Static/a_route_with_an_unknown_capability_is_refused.rs"]
pub mod a_route_with_an_unknown_capability_is_refused;

#[path = "Static/Support.rs"]
pub mod Support;
