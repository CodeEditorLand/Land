//! # Tabular::Storage::Table::Structure::Record: Record table definitions
//!
//! ## Contract
//!
//! - Each child `Const` MUST be a `TableDefinition<'static, &'static str,
//!   &'static [u8]>`; names are compile-time constants.
//!
//! ## Limits
//!
//! - Definitions only; readers and writers live in their owners.

pub mod Artefact;

pub mod Claim;

pub mod Obligation;

pub mod Operation;

pub mod Receipt;

pub mod Route;

pub mod Source;
