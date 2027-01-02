//! Hosted::Test::Scan::Cache: persistent scan cache lifecycle, collection and invalidation
//!
//! ## Contract
//!
//! - `Bind` covers root binding, auto-binding, unbinding and rebinding across
//!   workspace roots while preserving the process cache and persisted
//!   records.
//! - `Persist` covers parsed and directory persistence across a process-cache
//!   clear and corruption healing with directory metrics.
//! - `Invalidate` covers `Invalidate_Path`, `Invalidate_Prefix`,
//!   `Invalidate_Any` and `Note_Write` eviction of parsed and directory rows
//!   and parent manifests for cross-owner inputs.
//! - `Collect` covers bounded collection of stale process and persisted
//!   records and GC metrics aggregation.
//! - `Integrity` covers truncated, foreign-schema, wrong-payload and invalid
//!   scan entries being healed on read or evicted by collection while foreign
//!   namespaces survive.
//! - `Source` covers the `Source_Of` label following file stamp changes.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own
//!   contract.
//!
//! Schema index: declares the category modules `Bind`, `Collect`,
//! `Integrity`, `Invalidate`, `Persist` and `Source`; each leaf owns one
//! test.

#[path = "Cache/Bind.rs"]
pub mod Bind;

#[path = "Cache/Collect.rs"]
pub mod Collect;

#[path = "Cache/Integrity.rs"]
pub mod Integrity;

#[path = "Cache/Invalidate.rs"]
pub mod Invalidate;

#[path = "Cache/Persist.rs"]
pub mod Persist;

#[path = "Cache/Source.rs"]
pub mod Source;
