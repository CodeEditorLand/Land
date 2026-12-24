//! # LibraryStore::Inventory::S2: the S2 address families and their queries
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

#[path = "S2/Family.rs"]
pub mod Family;

#[path = "S2/Address.rs"]
pub mod Address;

