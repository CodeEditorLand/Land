//! # Reactive: pure reactive scheduling primitives
//!
//! ## Contract
//!
//! - `Schedule` MUST own the pure `Every:<seconds>[@<instant>]` parser, due
//!   comparison, and ISO-8601 UTC arithmetic (`After`, `Epoch`, `Stamp`).
//! - No store, family rows, I/O or external time crate.
//!
//! ## Limits
//!
//! - Pure time/schedule arithmetic only; Store owns the `Schedule` row family
//!   and its `Due`/`Run_Due` orchestration.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code
)]

pub mod Carrier;

pub mod Schedule;
