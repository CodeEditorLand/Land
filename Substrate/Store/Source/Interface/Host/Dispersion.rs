//! # Host::Dispersion: host override, provider and substitution rows
//!
//! ## Limits
//!
//! - Declaration file only; each child owns its contract and its rows.

#[path = "Dispersion/Override.rs"]
pub mod Override;

#[path = "Dispersion/Provider.rs"]
pub mod Provider;

#[path = "Dispersion/Substitution.rs"]
pub mod Substitution;
