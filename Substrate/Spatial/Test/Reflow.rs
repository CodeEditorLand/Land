//! # Spatial::Test::Reflow: cover recomputation, stale detection and batching
//!
//! ## Contract
//!
//! - `Apply` MUST clone a row, recompute its region from its path cover and
//!   reseal it without mutating the input.
//! - `Batch` MUST return reflowed rows and count only changed rows.
//! - `Stale` MUST name rows whose region disagrees with their path cover.
//!
//! ## Limits
//!
//! - One synthetic row type and fixed paths; no store families.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

//! Schema index: declares the test leaves under `Reflow/`; each leaf owns one
//! test.

#[path = "Reflow/Apply_Recomputes_The_Cover_And_Reseals_Without_Mutating_Input.rs"]
pub mod Apply_Recomputes_The_Cover_And_Reseals_Without_Mutating_Input;

#[path = "Reflow/Batch_Counts_Only_Changed_Rows.rs"]
pub mod Batch_Counts_Only_Changed_Rows;

#[path = "Reflow/Stale_Names_Rows_Whose_Region_Disagrees_With_Path.rs"]
pub mod Stale_Names_Rows_Whose_Region_Disagrees_With_Path;

#[path = "Reflow/Key_And_Cover_Helpers_Agree_With_Reflow.rs"]
pub mod Key_And_Cover_Helpers_Agree_With_Reflow;

#[path = "Reflow/Support.rs"]
pub mod Support;
