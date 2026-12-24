//! # LibraryStore::Contract: the source-model facts: capabilities, compositions, routes, selections, services, schemas, channels, proxies, commands and features
//!
//! ## Limits
//!
//! - Declaration file only; each child owns its contract and its rows.
//!
//! ## Categories
//!
//! - `Model` groups the model declarations: `Capability`, `Composition`,
//!   `Condition`, `Constraint`, `Feature` and `Schema`.
//! - `Surface` groups the routed service surface: `Channel`, `Command`, `Proxy`,
//!   `Route`, `Selection` and `Service`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`Contract::<Child>`) remains valid.

pub mod Model;

pub mod Surface;

pub use Model::*;

pub use Surface::*;
