//! # CLI::Run::Action::Inspect: inspect the store
//!
//! Router for the read-only verb children; each child owns its contract.

#[path = "Boundary_Show.rs"]
pub mod Boundary_Show;

#[path = "Check.rs"]
pub mod Check;

#[path = "Poll.rs"]
pub mod Poll;

#[path = "Reach.rs"]
pub mod Reach;

#[path = "Verify.rs"]
pub mod Verify;
