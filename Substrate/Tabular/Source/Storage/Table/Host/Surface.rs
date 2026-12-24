//! # Tabular::Storage::Table::Host::Surface: Surface table definitions
//!
//! ## Contract
//!
//! - Each child `Const` MUST be a `TableDefinition<'static, &'static str,
//!   &'static [u8]>`; names are compile-time constants.
//!
//! ## Limits
//!
//! - Definitions only; readers and writers live in their owners.

pub mod Dialect;

pub mod Export;

pub mod Mechanism;

pub mod Probe;

pub mod Proposal;

pub mod Reading;

pub mod Rule;

pub mod Surface;
