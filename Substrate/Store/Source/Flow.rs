//! # LibraryStore::Flow: the reducer machinery: hooks, schedules, connections, commitlog, cascade, rounds, reductions, reducers, rails, streams and fanout
//!
//! ## Limits
//!
//! - Declaration file only; each child owns its contract and its rows.
//!
//! ## Categories
//!
//! - `Reducers` groups the reducer machinery: `Cascade`, `Connection`,
//!   `Fanout`, `Rail`, `Reducer`, `Reduction` and `Round`.
//! - `Triggers` groups the write triggers and journals: `Commitlog`, `Hook`,
//!   `Schedule` and `Stream`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`Flow::<Child>`) remains valid.

pub mod Reducers;

pub mod Triggers;

pub use Reducers::*;

pub use Triggers::*;
