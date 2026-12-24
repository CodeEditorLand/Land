//! # Tabular::Storage::Table::Contract::Capability: Capability table definitions
//!
//! ## Contract
//!
//! - Each child `Const` MUST be a `TableDefinition<'static, &'static str,
//!   &'static [u8]>`; names are compile-time constants.
//!
//! ## Limits
//!
//! - Definitions only; readers and writers live in their owners.

pub mod Adapter;

pub mod Candidate;

pub mod Capability;

pub mod Feature;

pub mod Reducer;

pub mod Tool;

pub mod Tree;
