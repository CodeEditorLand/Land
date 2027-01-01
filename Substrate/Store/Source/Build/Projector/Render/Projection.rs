//! # Projector::Render::Projection: derived projection recipes
//!
//! ## Categories
//!
//! - `Recipe` groups the projection recipe steps: `Changes`, `Checks`,
//!   `Conditions`, `Diagnostics`, `Family` and `Features`.
//! - `Contract` groups the projection contract pieces: `Key`, `Receipts`,
//!   `Replay`, `Requirement` and `Schemas`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`Projection::<Child>`) remains valid.
//!
//! ## Limits
//!
//! - Declaration file only; each child owns its contract and its rows.

pub mod Recipe;

pub mod Contract;

pub use Recipe::*;

pub use Contract::*;
