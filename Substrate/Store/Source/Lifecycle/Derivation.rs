//! # LibraryStore::Lifecycle::Derivation: the derived-value machinery: control flows, derived values, flow projections and positions
//!
//! Router for the derivation children; each child owns its contract.

#[path = "ControlFlow.rs"]
pub mod ControlFlow;

#[path = "Derived.rs"]
pub mod Derived;

#[path = "FlowProjection.rs"]
pub mod FlowProjection;

#[path = "Position.rs"]
pub mod Position;
