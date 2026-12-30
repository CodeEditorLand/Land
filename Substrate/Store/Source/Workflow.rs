//! # LibraryStore::Workflow: the operating-procedure machinery: ports, steps, procedures, decisions, placements, workarounds, obligations, witnesses, receipts, claims and needs
//!
//! ## Limits
//!
//! - Declaration file only; each child owns its contract and its rows.
//!
//! ## Categories
//!
//! - `Structure` groups the workflow record declarations: `Claim`, `Decision`,
//!   `Need`, `Obligation`, `Placement`, `Step` and `Witness`.
//! - `Execution` groups the running machinery: `Port`, `Procedure`, `Receipt`
//!   and `Workaround`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`Workflow::<Child>`) remains valid.

pub mod Structure;

pub mod Execution;

pub use Structure::*;

pub use Execution::*;
