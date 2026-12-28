//! # Syntactic::Test::Machine: the TypeScript machine's inventory and round-trip
//!
//! ## Contract
//!
//! - `Machine::Read` MUST record the declared type annotation text of a
//!   variable, and leave `Type` as `None` when none was written.
//! - `Machine::Compose`/`Validate`/`Render` MUST round-trip every value kind
//!   the machine builds: literals, containers, `Reference`, generic `Call`,
//!   `Raw` and computed object keys, including those nested in containers.
//!
//! ## Limits
//!
//! - Exercises the pure OXC state machine only; the tsrs type-check gate is not
//!   invoked here.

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

//! Schema index: declares the test leaves under `Machine/`; each leaf owns one
//! test.

#[path = "Machine/Read_Collects_Type_Annotations.rs"]
mod Read_Collects_Type_Annotations;

#[path = "Machine/Round_Trips_References_Calls_And_Raw_Values.rs"]
mod Round_Trips_References_Calls_And_Raw_Values;

#[path = "Machine/Append_Builds_Typed_Declaration_And_Raw_Expression.rs"]
mod Append_Builds_Typed_Declaration_And_Raw_Expression;
