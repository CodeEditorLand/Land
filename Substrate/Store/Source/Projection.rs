//! # LibraryStore::Projection: the read-side projections: columns, filters, listeners, indexes, consumers, views, subscriptions, rules, probes and requirements
//!
//! ## Limits
//!
//! - Declaration file only; each child owns its contract and its rows.
//!
//! ## Categories
//!
//! - `Model` groups the read-side shape declarations: `Column`, `Filter`,
//!   `Index` and `View`.
//! - `Reactive` groups the reactive declarations: `Consumer`, `Listener`,
//!   `Probe`, `Requirement`, `Rule` and `Subscription`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`Projection::<Child>`) remains valid.

pub mod Model;

pub mod Reactive;

pub use Model::*;

pub use Reactive::*;
