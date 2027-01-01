//! # Constructive::Requirement::Declaration: the requirement table and its projection
//!
//! ## Contract
//!
//! - `Spec::DeclarationSpec` is one declared requirement with its subject, predicate,
//!   expected statement and gate.
//! - `Table::Spec::Const` is the complete declaration, each entry gated by a
//!   real test or check.
//! - `Records::Fn` projects every entry with a subject and a gate to a
//!   `Store::Projection::Requirement::Type` row.
//! - `Validate::Fn` refuses an entry whose id, subject, predicate, expected
//!   statement or gate is empty, and a duplicate id; `Requirement::Emit::Fn`
//!   runs it before projecting.
//!
//! ## Limits
//!
//! - Declaration data only; it does not run builds or cache state.

pub mod Spec;

pub mod Table;

pub mod Records;

pub mod Validate;
