//! # Tabular::Query::Select: predicate filtering and keyed sorting
//!
//! ## Contract
//!
//! - `Select::Fn` MUST filter by predicate, then sort by projected key; `Sort_By::Fn`
//!   MUST sort in place by projected key.
//! - Keys MUST be `Ord`; the original row order MUST NOT matter after sorting.
//!
//! ## Limits
//!
//! - Generic over rows; no family names or store reads.

pub mod Select;

pub mod Sort_By;
