//! # Reducer::Run::Derive::Graph: graph and capability derives
//!
//! Router for the graph-derive children; each child owns its contract and rows.

#[path = "Capability_Derive.rs"]
pub mod Capability_Derive;

#[path = "Connection_Derive.rs"]
pub mod Connection_Derive;

#[path = "Index_Derive.rs"]
pub mod Index_Derive;

#[path = "Subscription_Derive.rs"]
pub mod Subscription_Derive;
