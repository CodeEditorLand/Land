//! # Projector::Render::Inventory::Catalog: manifest inventory recipes
//!
//! Router for the manifest inventory children; each child owns its contract and
//! rows.

#[path = "Manifest.rs"]
pub mod Manifest;

#[path = "Manifests.rs"]
pub mod Manifests;

#[path = "Rails.rs"]
pub mod Rails;
