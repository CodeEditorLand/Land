//! # CLI::Run::Action: perform a store action
//!
//! ## Limits
//!
//! - Declaration file only; each child owns its contract and its rows.
//!
//! ## Categories
//!
//! - `Inspect` groups the read-only verbs: `Boundary_Show`, `Check`, `Poll`,
//!   `Reach` and `Verify`.
//! - `Mutate` groups the write verbs: `Advance`, `Machine`, `Project` and
//!   `Publish`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`Action::<Child>`) remains valid.

pub mod Inspect;

pub mod Mutate;

pub use Inspect::*;

pub use Mutate::*;
