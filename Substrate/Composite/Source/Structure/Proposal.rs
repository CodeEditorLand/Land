//! # Composite::Proposal: a feature idea projected into the codebase vocabulary
//!
//! ## Contract
//!
//! - A `Proposal` carries `ID`, `Title`, `Intent`, `Owner`, proposed
//!   `Dialects`, `Exports` and Atlas `Nodes`, `Constraints` and a digest.
//! - `Check` MUST refuse an empty id, owner, title or intent, a delimiter in
//!   those fields, duplicate dialect names, export ids or node ids, duplicate
//!   constraints, and any invalid descriptor; `Digest` MUST match `Text`.
//! - `Text`/`Parse` MUST round-trip; `Digest` is SHA-256 over `Text`.
//!
//! ## Limits
//!
//! - Pure value: no Atlas diff, no owner routing, no persistence and no state.
//! - Proposed nodes may parent to existing Atlas nodes; `Check` validates only
//!   their own shape.
//! - A proposal is speculative; nothing here mutates the codebase.

pub mod Proposal;
