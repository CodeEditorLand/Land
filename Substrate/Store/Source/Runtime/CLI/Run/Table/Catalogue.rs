//! # CLI::Run::Table::Catalogue: the table and plan readers: machines, manifests, plans, routes and their views
//!
//! Router for the catalogue children; each child owns its contract.

#[path = "Machines.rs"]
pub mod Machines;

#[path = "Manifests.rs"]
pub mod Manifests;

#[path = "Plan.rs"]
pub mod Plan;

#[path = "Plan_Show.rs"]
pub mod Plan_Show;

#[path = "Plans.rs"]
pub mod Plans;

#[path = "Route.rs"]
pub mod Route;

#[path = "Routes.rs"]
pub mod Routes;
