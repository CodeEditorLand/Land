//! # Spatial::Cell::Region: covers and `>`-joined paths
//!
//! ## Contract
//!
//! - `Cover::Fn` MUST sort/dedup valid 16-hex keys into a comma-joined cover.
//! - `Path_Cells::Fn` MUST split `>`-joined paths in order.
//! - `Validate_Path::Fn`/`Validate_Region::Fn` MUST parse every cell key and
//!   refuse the first invalid one.
//!
//! ## Limits
//!
//! - Pure string arithmetic only.

pub mod Cover;

pub mod Path_Cells;

pub mod Validate_Path;

pub mod Validate_Region;
