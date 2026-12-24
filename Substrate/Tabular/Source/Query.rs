//! # Tabular::Query: predicate filtering and keyed sorting
//!
//! ## Contract
//!
//! - `Filter::Allows::Fn` MUST evaluate a conjunction of `Field=Value` and
//!   `Field!=Value` terms; a malformed term refuses the row.
//! - `Select::Select::Fn` MUST filter by predicate then sort by projected key;
//!   `Sort_By::Fn` MUST sort in place by projected key.
//!
//! ## Limits
//!
//! - Generic over rows; no family names or store reads.

pub mod Filter;

pub mod Select;
