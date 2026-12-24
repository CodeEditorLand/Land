//! # Tabular::Storage: the record store, its tables and its addresses
//!
//! ## Contract
//!
//! - `Open::Access::Write::Fn`/`Read::Fn` MUST open one writer or many
//!   read-only readers in `SingleWriter` mode; `Row::Bytes::Fn` drains a table
//!   cursor into owned bytes and `Row::Parse::Fn` parses every row in order.
//! - `Address::Root::Fn`/`Resolve::Fn`/`Locate::Fn` MUST resolve repo-relative
//!   artefact addresses under the Land root.
//! - `Table::*::*::Const` MUST be the closed set of record-table definitions.
//!
//! ## Limits
//!
//! - Table-read mechanics and definitions only; family declarations and schemas
//!   stay in `Store`.

pub mod Address;

pub mod Open;

pub mod Row;

pub mod Table;
