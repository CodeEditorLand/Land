//! # Operational::Activation::Receipts: invocation attempts, outcomes and receipts
//!
//! Router for the receipt children; each child owns its contract.

#[path = "Invocation.rs"]
pub mod Invocation;

#[path = "Outcome.rs"]
pub mod Outcome;

#[path = "Receipt.rs"]
pub mod Receipt;
