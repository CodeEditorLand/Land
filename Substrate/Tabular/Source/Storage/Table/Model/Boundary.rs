//! # Tabular::Storage::Table::Model::Boundary: Boundary table definitions
//!
//! ## Contract
//!
//! - Each child `Const` MUST be a `TableDefinition<'static, &'static str,
//!   &'static [u8]>`; names are compile-time constants.
//!
//! ## Limits
//!
//! - Definitions only; readers and writers live in their owners.

pub mod Boundary;

pub mod Connection;

pub mod ExtensionPoint;

pub mod Hook;

pub mod Schedule;
