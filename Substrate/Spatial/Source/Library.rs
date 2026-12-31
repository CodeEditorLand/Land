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

pub mod Cell;

pub mod Reflow;

pub mod Query;

pub mod Path;
