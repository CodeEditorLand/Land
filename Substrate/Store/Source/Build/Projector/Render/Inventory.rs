//! # Projector::Render::Inventory: inventory and contract projection recipes
//!
//! ## Categories
//!
//! - `Surface` groups the surface inventory recipes: `Capabilities`, `Channels`,
//!   `Compositions`, `Proxies`, `Routes` and `Services`.
//! - `Catalog` groups the manifest recipes: `Manifest`, `Manifests` and
//!   `Rails`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`Inventory::<Child>`) remains valid.
//!
//! ## Limits
//!
//! - Declaration file only; each child owns its contract and its rows.

pub mod Surface;

pub mod Catalog;

pub use Surface::*;

pub use Catalog::*;
