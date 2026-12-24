//! # CLI::Run::Table: read a table or run its derivation
//!
//! ## Limits
//!
//! - Declaration file only; each child owns its contract and its rows.
//!
//! ## Categories
//!
//! - `Catalogue` groups the table and plan readers: `Machines`, `Manifests`,
//!   `Plan`, `Plan_Show`, `Plans`, `Route` and `Routes`.
//! - `Derivations` groups the derivation runners: `Fanout`, `Freeze`, `Rails`
//!   and `Reducers`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`Table::<Child>`) remains valid.

pub mod Catalogue;

pub mod Derivations;

pub use Catalogue::*;

pub use Derivations::*;
