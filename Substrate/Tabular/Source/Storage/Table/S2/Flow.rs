//! # Tabular::Storage::Table::S2::Flow: Flow table definitions
//!
//! ## Contract
//!
//! - Each child `Const` MUST be a `TableDefinition<'static, &'static str,
//!   &'static [u8]>`; names are compile-time constants.
//!
//! ## Limits
//!
//! - Definitions only; readers and writers live in their owners.

pub mod ControlFlow;

pub mod FlowProjection;

pub mod Provider;

pub mod Transition;
