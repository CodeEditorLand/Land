//! # CLI::Run::Lifecycle::Mutation: the lifecycle writes: change, land, migrate, normalise and refresh
//!
//! Router for the mutation children; each child owns its contract.

#[path = "Change.rs"]
pub mod Change;

#[path = "Land.rs"]
pub mod Land;

#[path = "Migrate.rs"]
pub mod Migrate;

#[path = "Normalise.rs"]
pub mod Normalise;

#[path = "Refresh.rs"]
pub mod Refresh;
