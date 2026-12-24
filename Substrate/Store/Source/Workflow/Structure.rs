//! # LibraryStore::Workflow::Structure: workflow record and structure declarations
//!
//! Router for the structure children; each child owns its contract.

#[path = "Claim.rs"]
pub mod Claim;

#[path = "Decision.rs"]
pub mod Decision;

#[path = "Need.rs"]
pub mod Need;

#[path = "Obligation.rs"]
pub mod Obligation;

#[path = "Placement.rs"]
pub mod Placement;

#[path = "Step.rs"]
pub mod Step;

#[path = "Witness.rs"]
pub mod Witness;
