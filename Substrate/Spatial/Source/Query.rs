//! # Spatial::Query: subtree queries over path-bearing rows
//!
//! ## Contract
//!
//! - `Filter::In::Fn` MUST keep rows whose path cell parses and lies inside
//!   `Cell`; `Filter::In_Path::Fn` MUST derive `Cell` from path parts;
//!   `Filter::Linked_In::Fn` MUST keep rows whose target row's path cell lies
//!   inside `Cell`; `Filter::Lookup::Fn` MUST return the first matching key's
//!   value; `Filter::Cells_In::Fn`/`Cells_In_Path::Fn` MUST derive the range
//!   from `Cell` and call the caller's reader.
//! - A row whose path cell does not parse MUST be excluded; no rows MUST yield
//!   an empty result.
//!
//! ## Limits
//!
//! - Generic over `Row::Path_Row::Trait`/`Row::Link_Row::Trait`/
//!   `Row::Keyed_Row::Trait`; concrete S2 row families live in `Store`.
//! - Store reads (`Cells_In` closure) stay with the caller; linked queries use
//!   the provided target slice.

pub mod Filter;

pub mod Row;
