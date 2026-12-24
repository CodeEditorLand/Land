//! # Operational::Reduce: in-memory reducers over record lists
//!
//! ## Contract
//!
//! - `By_Key::Fn` MUST sort and dedup by key; `Referrers::Fn` MUST count
//!   distinct referrers excluding the declaring file; both MUST be pure
//!   functions over the given slice.
//! - The same rows MUST always reduce to the same bytes.
//!
//! ## Limits
//!
//! - In-memory only; no I/O.
//! - One generic reducer owns ordering and dedup for every fact.

pub mod By_Key;

pub mod Referrers;
