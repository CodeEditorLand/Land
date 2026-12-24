//! # Tabular::Storage::Table::Contract::Service: Service table definitions
//!
//! ## Contract
//!
//! - Each child `Const` MUST be a `TableDefinition<'static, &'static str,
//!   &'static [u8]>`; names are compile-time constants.
//!
//! ## Limits
//!
//! - Definitions only; readers and writers live in their owners.

pub mod Channel;

pub mod Consumer;

pub mod Requirement;

pub mod Schema;

pub mod Service;
