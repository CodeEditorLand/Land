//! # Tabular::Storage::Table::Model::Schema: Schema table definitions
//!
//! ## Contract
//!
//! - Each child `Const` MUST be a `TableDefinition<'static, &'static str,
//!   &'static [u8]>`; names are compile-time constants.
//!
//! ## Limits
//!
//! - Definitions only; readers and writers live in their owners.

pub mod Column;

pub mod Concept;

pub mod Filter;

pub mod Index;

pub mod Listener;
