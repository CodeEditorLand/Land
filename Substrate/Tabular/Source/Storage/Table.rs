//! # Tabular::Storage::Table: the closed set of record tables
//!
//! ## Contract
//!
//! - Every table MUST be a `const TableDefinition<'static, &'static str,
//!   &'static [u8]>`; names are compile-time constants.
//! - Values MUST be canonical JSON bytes; keys MUST be the semantic identity
//!   string.
//! - Adding or renaming a table MUST be treated as a migration of the stored
//!   format.
//! - `Metadata_For::Fn` MUST build the per-projection metadata key.
//!
//! ## Limits
//!
//! - Table definitions only; readers/writers and family schemas stay in their
//!   owners.
//! - No runtime table construction and no second value encoding.

pub mod Contract;

pub mod Foundation;

pub mod Host;

pub mod Metadata_For;

pub mod Model;

pub mod S2;

pub mod Structure;
