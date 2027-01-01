//! # Tabular::Query::Filter: typed predicate terms over canonical Container rows
//!
//! ## Contract
//!
//! - `Predicate::Type` is the one typed predicate model: a conjunction of slot,
//!   field and facet terms over canonical `Carrier::TypeDescriptor` Container
//!   rows.
//! - `Allows::Fn` MUST parse a boundary expression into typed terms and
//!   evaluate them; a malformed term MUST return `false`.
//! - A missing slot/field/facet MUST fail the term for both operators.
//!
//! ## Limits
//!
//! - Pure predicate evaluation over canonical Container rows; no JSON values,
//!   no store reads and no family rows.

pub mod Allows;

pub mod Predicate;
