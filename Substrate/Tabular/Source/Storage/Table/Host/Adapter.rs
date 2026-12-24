//! # Tabular::Storage::Table::Host::Adapter: Adapter table definitions
//!
//! ## Contract
//!
//! - Each child `Const` MUST be a `TableDefinition<'static, &'static str,
//!   &'static [u8]>`; names are compile-time constants.
//!
//! ## Limits
//!
//! - Definitions only; readers and writers live in their owners.

pub mod Host;

pub mod HostTemplate;

pub mod Host_Contract;

pub mod Host_Entry;

pub mod Host_Override;

pub mod Host_Provider;

pub mod Host_Substitution;
