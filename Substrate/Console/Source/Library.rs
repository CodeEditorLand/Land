//! # Console: the shared Console capability

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables
)]
//! ## What this is
//!
//! The capability below every Element that the Console (and any Element that
//! includes this crate) uses: the OTLP trace/log pipe and the session cursor
//! shared by the live surface.
//!
//! ## Why it exists
//!
//! The telemetry pipe started inside `Maintain`'s Console. Moving it here means
//! every Element reaches the same pipe through a normal Cargo dependency
//! (`Console = { path = "../../Shared/Console" }`), while the live prompt
//! (`telemetry on|off|status`) stays in the Console alone.
//!
//! ## What it refuses
//!
//! - A second exporter: `Telemetry` is the one raw-HTTP OTLP path.

#[macro_use]
pub mod Template;

pub mod Telemetry;

#[cfg(test)]
mod Test;
