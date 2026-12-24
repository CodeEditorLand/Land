//! # Tabular::Storage::Table::Model::State: State table definitions
//!
//! ## Contract
//!
//! - Each child `Const` MUST be a `TableDefinition<'static, &'static str,
//!   &'static [u8]>`; names are compile-time constants.
//!
//! ## Limits
//!
//! - Definitions only; readers and writers live in their owners.

pub mod Decision;

pub mod Delta;

pub mod Event;

pub mod Position;

pub mod Reference;

pub mod State;

pub mod StateFamily;

pub mod Substitution;
