//! # CLI::Run::Inspect::Observations: the runtime observations: listeners, steps, subscriptions, surfaces and touches
//!
//! Router for the observation children; each child owns its contract.

#[path = "Listeners.rs"]
pub mod Listeners;

#[path = "Steps.rs"]
pub mod Steps;

#[path = "Subscriptions.rs"]
pub mod Subscriptions;

#[path = "Surface.rs"]
pub mod Surface;

#[path = "Touches.rs"]
pub mod Touches;
