//! # Tabular::Storage::Table::Model::Policy: Policy table definitions
//!
//! ## Contract
//!
//! - Each child `Const` MUST be a `TableDefinition<'static, &'static str,
//!   &'static [u8]>`; names are compile-time constants.
//!
//! ## Limits
//!
//! - Definitions only; readers and writers live in their owners.

pub mod Extension;

pub mod Keybinding;

pub mod Menu;

pub mod Placement;

pub mod Policy;

pub mod Require;

pub mod Workaround;
