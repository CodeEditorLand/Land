//! # Constructive::Requirement::Requirements_Test::Models: categorized test leaves
//!
//! ## Categories
//!
//! - `Mountain` groups the mountain model, manifest, rails, capabilities,
//!   commands, editor-plan and routes tests.
//! - `Surface` groups the wind, sky and maintain tests.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`Models::<Child>`) remains valid.
//!
//! Schema index: declares the category routers; each leaf owns one test.

#[path = "Models/Mountain.rs"]
pub mod Mountain;

#[path = "Models/Surface.rs"]
pub mod Surface;

pub use Mountain::*;

pub use Surface::*;
