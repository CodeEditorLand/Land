//! # Tabular::Storage::Table: the closed set of record tables
//!
//! ## Contract
//!
//! - Every table MUST be a `const TableDefinition<'static, &'static str,
//!   &'static [u8]>`; names are compile-time constants.
//! - Keys MUST be the semantic identity string. Family tables hold canonical
//!   typed binary rows of `Tabular::Record::Codec` (`LTF1`, written through
//!   `LibraryStore::Foundation::Family::Codec`), never JSON text; `Derived`
//!   tables hold the versioned compact binary row of
//!   `LibraryStore::Derived::Codec`, never JSON; `Cache` tables hold the typed
//!   binary cache records of `LibraryStore::Cache`, never JSON. JSON
//!   encode/decode lives only in `Tabular::Record::JSON` at external wire
//!   boundaries.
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

pub mod Cache;

pub mod Derived;

pub mod Foundation;

pub mod Host;

pub mod Knowledge;

pub mod Metadata_For;

pub mod Model;

pub mod S2;

pub mod Structure;

pub mod Upstream;
