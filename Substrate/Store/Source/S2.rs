//! # LibraryStore::S2: the S2 address families and their queries
//!
//! ## Contract
//!
//! - Declares the children `Cell`, `Flow`, `Gate`, `Invocation`, `Link`,
//!   `Policy`, `Query`, `Reflow`, `Sequence` and `Shape`.
//! - Every S2 row addresses a canonical 16-hex cell and seals its digest.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own the families,
//!   the queries, the reflow and the closure gate.
//! - No S2 crate needed: pure u64 address algebra.

pub mod Cell;

pub mod Flow;

pub mod Gate;

pub mod Invocation;

pub mod Link;

pub mod Policy;

pub mod Query;

pub mod Reflow;

pub mod Sequence;

pub mod Shape;
