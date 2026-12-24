//! # Tabular::Storage::Table::Structure::Fault: Fault table definitions
//!
//! ## Contract
//!
//! - Each child `Const` MUST be a `TableDefinition<'static, &'static str,
//!   &'static [u8]>`; names are compile-time constants.
//!
//! ## Limits
//!
//! - Definitions only; readers and writers live in their owners.

pub mod Check;

pub mod Diagnostic;

pub mod Error;

pub mod Key;

pub mod Need;

pub mod Terminal;
