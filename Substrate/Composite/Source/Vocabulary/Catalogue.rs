//! # Composite::Catalogue: the 12 Divisions and their 4 Operations each
//!
//! ## Contract
//!
//! - `All` returns the 12 Divisions x 4 Operations in declaration order;
//!   `Division::Find` and the Operation lookups resolve by name; `Number` is
//!   the canonical address.
//!
//! ## Limits
//!
//! - Declaration data; it does not execute an Operation.

pub mod Division;

pub mod Lookup;

pub mod Validate;
