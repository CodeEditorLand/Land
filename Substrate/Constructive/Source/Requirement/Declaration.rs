//! # Constructive::Requirement::Declaration: the requirement table and its projection
//!
//! ## Contract
//!
//! - `Spec::Struct` is one declared requirement with its subject, predicate,
//!   expected statement and gate.
//! - `Table::Spec::Const` is the complete declaration, each entry gated by a
//!   real test or check.
//! - `Records::Fn` projects every entry with a subject and a gate to a
//!   `Store::Projection::Requirement::Type` row.
//!
//! ## Limits
//!
//! - Declaration data only; it does not run builds or cache state.

pub mod Spec;

pub mod Table;

pub mod Records;
