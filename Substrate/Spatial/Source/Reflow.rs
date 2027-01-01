//! # Spatial::Reflow: recompute a row's cover and reseal it
//!
//! ## Contract
//!
//! - `Apply::Fn` MUST clone a row, recompute its region from its path via
//!   `Cell::Region::Cover::Fn`/`Path_Cells::Fn`, then reseal it; `Batch::Fn`
//!   MUST reflow a slice and count changed rows; `Stale::Fn` MUST return ids
//!   whose region disagrees with their path's cover.
//! - A row implementing `Row::ReflowRowTrait` MUST supply id, path, region, region
//!   setter and reseal.
//!
//! ## Limits
//!
//! - Generic over the row trait; concrete S2 row families live in `Store`.
//! - No store reads or batch orchestration here.

pub mod Apply;

pub mod Batch;

pub mod Row;

pub mod Stale;
