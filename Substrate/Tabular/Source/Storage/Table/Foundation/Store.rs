//! # Tabular::Storage::Table::Foundation::Store: Store table definitions
//!
//! ## Contract
//!
//! - Each child `Const` MUST be a `TableDefinition<'static, &'static str,
//!   &'static [u8]>`; names are compile-time constants.
//!
//! ## Limits
//!
//! - Definitions only; readers and writers live in their owners.

pub mod Commitlog;

pub mod Freeze;

pub mod Generation;

pub mod Lock;

pub mod Produced_By;

pub mod View;
