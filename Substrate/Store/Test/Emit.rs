//! # LibraryStore::Test::Emit: cfg flag emission for compositions and subscriptions
//!
//! ## Contract
//!
//! - `Emit::Cfg_Flags(<Composition>, <Capabilities>) -> String` MUST declare a
//!   `rustc-check-cfg` for every compiled capability with a non-empty feature,
//!   enable a `rustc-cfg` only for capabilities the composition provides, and
//!   MUST omit uncompiled capabilities and empty features.
//! - `Cfg_Flags` MUST return the empty string when no capability is compiled.
//! - `Emit::Cfg_Flags_From(<Rails>, <Subscriptions>) -> String` MUST declare a
//!   check-cfg for every `Cfg` subscription with non-empty detail, enable only
//!   subscriptions whose rail is `On`, and MUST ignore non-`Cfg` consumers and
//!   subscriptions without a rail.
//! - `Cfg_Flags_From` MUST return the empty string when there are no `Cfg`
//!   subscriptions with a detail.
//! - Output MUST end with a newline and list check-cfgs before cfg lines.
//!
//! ## Limits
//!
//! - Covers fixed fixtures; it does not cover duplicate capability ids or
//!   ordering of subscriptions beyond insertion order.
//! - No Cargo invocation or compiled output is tested.
//!
//! Because: emitted cfg lines are consumed by Cargo, so declaring and enabling
//! flags are separate, ordered steps.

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

#[path = "Emit/cfg_flags_checks_compiled_capabilities_and_enables_provided_ones.rs"]
pub mod cfg_flags_checks_compiled_capabilities_and_enables_provided_ones;

#[path = "Emit/cfg_flags_are_empty_without_compiled_capabilities.rs"]
pub mod cfg_flags_are_empty_without_compiled_capabilities;

#[path = "Emit/cfg_flags_from_checks_cfg_subscriptions_and_enables_only_on_rails.rs"]
pub mod cfg_flags_from_checks_cfg_subscriptions_and_enables_only_on_rails;

#[path = "Emit/cfg_flags_from_is_empty_without_cfg_subscriptions.rs"]
pub mod cfg_flags_from_is_empty_without_cfg_subscriptions;

#[path = "Emit/table_header_strips_markdown_fence.rs"]
pub mod table_header_strips_markdown_fence;

#[path = "Emit/command_registry_keeps_case_colliding_constants_distinct.rs"]
pub mod command_registry_keeps_case_colliding_constants_distinct;

#[path = "Emit/table_template_emits_static_lifetimes.rs"]
pub mod table_template_emits_static_lifetimes;

#[path = "Emit/table_template_interns_repeated_string_columns.rs"]
pub mod table_template_interns_repeated_string_columns;
