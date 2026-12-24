//! # Tabular::Query::Filter: row predicate expressions over JSON values
//!
//! ## Contract
//!
//! - `Allows::Fn` MUST evaluate a conjunction of `Field=Value` and
//!   `Field!=Value` terms; a malformed term MUST return `false`.
//! - `Field`/`Expected` MUST be non-empty; a missing field MUST fail the term.
//!
//! ## Limits
//!
//! - Pure JSON predicate evaluation; no store reads or family rows.

pub mod Allows;
