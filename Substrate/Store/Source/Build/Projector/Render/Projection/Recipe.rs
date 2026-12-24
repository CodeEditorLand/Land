//! # Projector::Render::Projection::Recipe: projection recipe steps
//!
//! Router for the projection recipe children; each child owns its contract and
//! rows.

#[path = "Changes.rs"]
pub mod Changes;

#[path = "Checks.rs"]
pub mod Checks;

#[path = "Conditions.rs"]
pub mod Conditions;

#[path = "Diagnostics.rs"]
pub mod Diagnostics;

#[path = "Family.rs"]
pub mod Family;

#[path = "Features.rs"]
pub mod Features;
