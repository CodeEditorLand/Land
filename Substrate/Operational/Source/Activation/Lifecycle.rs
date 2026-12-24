//! # Operational::Activation::Lifecycle: the activation vocabulary and state machine: activations, cues, guards, machines, reasons and states
//!
//! Router for the lifecycle children; each child owns its contract.

#[path = "Activation.rs"]
pub mod Activation;

#[path = "Cue.rs"]
pub mod Cue;

#[path = "Guard.rs"]
pub mod Guard;

#[path = "Machine.rs"]
pub mod Machine;

#[path = "Reason.rs"]
pub mod Reason;

#[path = "State.rs"]
pub mod State;
