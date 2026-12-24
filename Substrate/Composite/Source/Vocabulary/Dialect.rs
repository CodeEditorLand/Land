//! # Composite::Dialect: one namespaced, versioned export vocabulary
//!
//! ## Contract
//!
//! - `Dialect` carries `Name`, `Version` and `Operations`.
//! - `Check` MUST refuse an empty name, version or operation list, a name
//!   without a namespace dot, whitespace in any name, and duplicate operations.
//! - `Has` MUST answer whether the dialect declares one operation.
//! - `Text`/`Parse` MUST round-trip; `Digest` is SHA-256 over `Text`.
//!
//! ## Limits
//!
//! - Pure descriptor: no registry, no store, no Element names, no verifier for
//!   operation payloads.

pub mod Dialect;
