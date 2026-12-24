//! # Tabular::Storage::Table::Contract::Fact: Fact table definitions
//!
//! ## Contract
//!
//! - Each child `Const` MUST be a `TableDefinition<'static, &'static str,
//!   &'static [u8]>`; names are compile-time constants.
//!
//! ## Limits
//!
//! - Definitions only; readers and writers live in their owners.

pub mod Composition;

pub mod FactKind;

pub mod Manifest;

pub mod Mined;

pub mod Port;

pub mod Session;

pub mod Step;

pub mod Turn;
