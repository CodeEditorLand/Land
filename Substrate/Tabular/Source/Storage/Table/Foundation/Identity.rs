//! # Tabular::Storage::Table::Foundation::Identity: Identity table definitions
//!
//! ## Contract
//!
//! - Each child `Const` MUST be a `TableDefinition<'static, &'static str,
//!   &'static [u8]>`; names are compile-time constants.
//!
//! ## Limits
//!
//! - Definitions only; readers and writers live in their owners.

pub mod Clock;

pub mod ClockKey;

pub mod Metadata;

pub mod MetadataKey;
