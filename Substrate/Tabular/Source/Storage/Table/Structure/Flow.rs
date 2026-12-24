//! # Tabular::Storage::Table::Structure::Flow: Flow table definitions
//!
//! ## Contract
//!
//! - Each child `Const` MUST be a `TableDefinition<'static, &'static str,
//!   &'static [u8]>`; names are compile-time constants.
//!
//! ## Limits
//!
//! - Definitions only; readers and writers live in their owners.

pub mod Constraint;

pub mod Machine;

pub mod Plan;

pub mod Rail;

pub mod Reduction;

pub mod Selection;

pub mod Subscription;

pub mod Touch;
