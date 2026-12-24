//! # Projective::Render::Tables: the projection shape and its renderers
//!
//! Router for the table children; each child owns its contract.

#[path = "Column.rs"]
pub mod Column;

#[path = "Family.rs"]
pub mod Family;

#[path = "Plan.rs"]
pub mod Plan;

#[path = "Render.rs"]
pub mod Render;
