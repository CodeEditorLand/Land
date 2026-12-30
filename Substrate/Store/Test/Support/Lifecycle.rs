//! # LibraryStore::Test::Support::Lifecycle: Lifecycle test helpers
//!
//! ## Contract
//!
//! - Schema index: declares the helper fixtures of the Lifecycle targets.

#[path = "Lifecycle/Machine.rs"]
pub mod Machine;

#[path = "Lifecycle/State.rs"]
pub mod State;

#[path = "Lifecycle/Terminal.rs"]
pub mod Terminal;

#[path = "Lifecycle/Transition.rs"]
pub mod Transition;
