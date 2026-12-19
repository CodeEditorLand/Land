//! # Spatial: pure spatial address algebra
//!
//! ## Contract
//!
//! - `Cell`, `Reflow` and `Query` MUST own the pure S2 u64 key, parent/child,
//!   range, path, cover, row-reflow and subtree-query helpers.
//! - No store, family rows or external S2 crate.
//!
//! ## Limits
//!
//! - Pure arithmetic only; Store owns the S2 row families and validation.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code
)]

pub mod Cell;

pub mod Reflow;

pub mod Query;
