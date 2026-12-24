//! # S2::Address: S2 address queries, reflow and closure gate
//!
//! ## Limits
//!
//! - Declaration file only; each child owns its contract and its rows.

#[path = "Address/Gate.rs"]
pub mod Gate;

#[path = "Address/Query.rs"]
pub mod Query;

#[path = "Address/Reflow.rs"]
pub mod Reflow;
