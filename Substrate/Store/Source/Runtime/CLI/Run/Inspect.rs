//! # CLI::Run::Inspect: inspect the store's contracts and state
//!
//! ## Limits
//!
//! - Declaration file only; each child owns its contract and its rows.
//!
//! ## Categories
//!
//! - `Records` groups the record readers: `Host`, `Hosts`, `Key`,
//!   `Schema_Show` and `Services`.
//! - `Observations` groups the runtime observations: `Listeners`, `Steps`,
//!   `Subscriptions`, `Surface` and `Touches`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`Inspect::<Child>`) remains valid.

pub mod Records;

pub mod Observations;

pub use Records::*;

pub use Observations::*;
