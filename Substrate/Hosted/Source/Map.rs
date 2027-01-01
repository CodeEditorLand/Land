//! # Hosted::Map: map-row reading and exact-row filtering
//!
//! ## Contract
//!
//! - Declares the leaves: `Error` (a read or parse failure), `Read` (read and
//!   parse a map file), `Rows` (the `files` array), `Match` (the row's `match`
//!   kind), `Field` (a string row field), `Exact` (rows whose `match` is
//!   `exact`) and `Fields` (the candidate/surface/tile fields).
//! - `MUST` refuse unreadable or malformed map files with an
//!   `Error::MapErrorEnum` carrying the exact underlying message (mechanism:
//!   `Result`).
//! - `MUST` default a missing `match` kind to `none` (mechanism: `Match::Fn`).
//!
//! ## Limits
//!
//! - Does not require a `files` array; callers decide whether a missing array
//!   is an error or an empty map.
//!
//! Schema index: `Map` declares its child modules.

pub mod Error;

pub mod Exact;

pub mod Field;

pub mod Fields;

pub mod Match;

pub mod Read;

pub mod Rows;
