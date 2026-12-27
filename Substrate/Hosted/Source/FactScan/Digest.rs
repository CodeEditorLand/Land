//! # Hosted::FactScan::Digest: digest helpers for structured key material
//!
//! ## Contract
//!
//! - `JSON::Fn(Value) -> Option<String>`: SHA-256 of the JSON serialization of
//!   any serializable key material, or `None` when serialization fails.
//! - `Pairs::Fn(Table) -> String`: SHA-256 of every `(key, value)` pair in the
//!   map's key order, each written as `<key length>:<key><value
//!   length>:<value>`.
//! - `MUST` be deterministic for equal inputs and never panic on any input.
//!
//! ## Limits
//!
//! - `JSON` depends on field order and every serialized field of its input.
//! - `Pairs` relies on its map being key-sorted; length prefixes make the
//!   material unambiguous without escaping.

pub mod JSON;

pub mod Pairs;
