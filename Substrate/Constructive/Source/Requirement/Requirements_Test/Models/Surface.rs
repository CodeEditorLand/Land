//! # Constructive::Requirement::Requirements_Test::Models::Surface: wind, sky and maintain tests
//!
//! Router for the surface test children; each child owns one test.

#[path = "wind_model_current.rs"]
pub mod wind_model_current;

#[path = "wind_services_current.rs"]
pub mod wind_services_current;

#[path = "sky_model_current.rs"]
pub mod sky_model_current;

#[path = "maintain_model_current.rs"]
pub mod maintain_model_current;

#[path = "maintain_features_current.rs"]
pub mod maintain_features_current;
