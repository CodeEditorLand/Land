//! # Console: the shared Console capability
//!
//! ## Contract
//!
//! - `Telemetry::Emit::Traces::Span::Fn` / `Telemetry::Emit::Log::Fn` /
//!   `Telemetry::Emit::Events::Event::Fn` /
//!   `Telemetry::Emit::Metrics::Metric_Gated::Fn` MUST emit OTLP JSON over HTTP
//!   to the configured collector and MUST be fire-and-forget.
//! - `Telemetry::Control::Switch::Set::Fn(<On>)` is the one telemetry switch;
//!   the environment default is `ConsoleTelemetry=on`.
//! - `Telemetry::Runtime::Session::Begin::Fn` MUST record the session start and
//!   mint the root span id.
//!
//! ## Limits
//!
//! - No silent write into the tree; the exporter speaks HTTP only.
//! - The live prompt (`telemetry on|off|status`) stays in Maintain's Console,
//!   not here.
//! - A second exporter is forbidden; `Telemetry` is the one raw-HTTP OTLP path.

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

pub mod Carrier;

#[macro_use]
pub mod Template;

pub mod DevLog;

pub mod Telemetry;

#[cfg(test)]
mod Test;
