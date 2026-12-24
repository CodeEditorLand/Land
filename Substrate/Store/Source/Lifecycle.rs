//! # LibraryStore::Lifecycle: the state and lifecycle facts: events, state families, deltas, transitions, flows, positions, machines and terminals
//!
//! ## Limits
//!
//! - Declaration file only; each child owns its contract and its rows.
//!
//! ## Categories
//!
//! - `Derivation` groups the derived-value machinery: `ControlFlow`, `Derived`,
//!   `FlowProjection` and `Position`.
//! - `Dynamics` groups the state and transition declarations: `Delta`, `Event`,
//!   `Machine`, `State`, `StateFamily`, `Terminal` and `Transition`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`Lifecycle::<Child>`) remains valid.

pub mod Derivation;

pub mod Dynamics;

pub use Derivation::*;

pub use Dynamics::*;
