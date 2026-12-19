//! # Console: the shared Console capability
//!
//! ## Contract
//!
//! - `Telemetry::Span/Log/Event` MUST emit OTLP JSON over HTTP to the
//!   configured collector and MUST be fire-and-forget.
//! - `Set(<On>)` is the one telemetry switch; the environment default is
//!   `ConsoleTelemetry=on`.
//! - `Begin` MUST record the session start and mint the root span id.
//!
//! ## Limits
//!
//! - No silent write into the tree; the exporter speaks HTTP only.
//! - The live prompt (`telemetry on|off|status`) stays in Maintain's Console,
//!   not here.
//! - A second exporter is forbidden; `Telemetry` is the one raw-HTTP OTLP path.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, dead_code, unused_imports, unused_variables, unused_assignments, clippy::single_match)]

#[macro_use]
pub mod Template;

pub mod Telemetry;

#[cfg(test)]
mod Test;
