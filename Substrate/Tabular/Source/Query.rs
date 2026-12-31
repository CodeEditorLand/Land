//! # Tabular::Query: typed predicate filtering and keyed sorting over canonical Container rows
//!
//! ## Contract
//!
//! - `Filter::Predicate::Type` is the one typed predicate model over canonical
//!   `Carrier::TypeDescriptor` Container rows; `Filter::Allows::Fn` MUST
//!   evaluate a conjunction of typed slot/field/facet terms and refuse a
//!   malformed term.
//! - `Select::Select::Fn` MUST filter canonical Container rows by predicate
//!   then sort by projected key; `Sort_By::Fn` MUST sort in place by projected
//!   key.
//!
//! ## Limits
//!
//! - Generic over rows; no family names or store reads.

pub mod Filter;

pub mod Select;
