//! # CLI::Run::Table::Derivations: the derivation runners: fanout, freeze, rails and reducers
//!
//! Router for the derivation children; each child owns its contract.

#[path = "Fanout.rs"]
pub mod Fanout;

#[path = "Freeze.rs"]
pub mod Freeze;

#[path = "Rails.rs"]
pub mod Rails;

#[path = "Reducers.rs"]
pub mod Reducers;
