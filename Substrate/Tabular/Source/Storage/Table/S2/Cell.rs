//! # Tabular::Storage::Table::S2::Cell: Cell table definitions
//!
//! ## Contract
//!
//! - Each child `Const` MUST be a `TableDefinition<'static, &'static str,
//!   &'static [u8]>`; names are compile-time constants.
//!
//! ## Limits
//!
//! - Definitions only; readers and writers live in their owners.

pub mod S2Cell;

pub mod S2Flow;

pub mod S2Invocation;

pub mod S2Link;

pub mod S2Policy;

pub mod S2Sequence;

pub mod S2Shape;
