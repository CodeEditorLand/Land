//! # Spatial::Query::Filter: subtree, linked, lookup and range queries
//!
//! ## Contract
//!
//! - `In::Fn` keeps rows whose path cell parses and lies inside `Cell`.
//! - `In_Path::Fn` derives `Cell` from path parts; `Linked_In::Fn` keeps rows
//!   whose target row's path cell lies inside `Cell`.
//! - `Lookup::Fn` returns the first matching key's value.
//! - `Cells_In::Fn`/`Cells_In_Path::Fn` derive the range from `Cell` and call
//!   the caller's reader.
//!
//! ## Limits
//!
//! - Generic over the row traits; no store reads beyond the caller's closure.

pub mod Cells_In;

pub mod Cells_In_Path;

pub mod In;

pub mod In_Path;

pub mod Linked_In;

pub mod Lookup;

mod Path_Cell;
