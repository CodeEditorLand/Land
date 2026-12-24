//! # Composite::Coordinate: structural, parametric and operational coordinates
//!
//! ## Contract
//!
//! - `Coordinate` is one address in Composite's three-address model; `Parse`
//!   splits on `/` and drops empty segments; `Validate` refuses an empty or
//!   non-canonical segment; `Digest` hashes the canonical text.
//!
//! ## Limits
//!
//! - Pure value type; no I/O.

pub mod Coordinate;
