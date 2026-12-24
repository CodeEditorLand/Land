//! # Projector::Render::Inventory::Surface: surface inventory recipes
//!
//! Router for the surface inventory children; each child owns its contract and
//! rows.

#[path = "Capabilities.rs"]
pub mod Capabilities;

#[path = "Channels.rs"]
pub mod Channels;

#[path = "Compositions.rs"]
pub mod Compositions;

#[path = "Proxies.rs"]
pub mod Proxies;

#[path = "Routes.rs"]
pub mod Routes;

#[path = "Services.rs"]
pub mod Services;
