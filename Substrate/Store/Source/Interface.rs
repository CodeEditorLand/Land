//! # LibraryStore::Interface: the boundary contracts: hosts, exports, dialects, proposals, readings, extensions and substitutions
//!
//! ## Limits
//!
//! - Declaration file only; each child owns its contract and its rows.
//!
//! ## Categories
//!
//! - `Adapter` groups the host and extension boundary: `Boundary`, `Extension`,
//!   `ExtensionPoint`, `Host` and `Substitution`.
//! - `Exchange` groups the exchanged declarations: `Dialect`, `Export`,
//!   `Proposal` and `Reading`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`Interface::<Child>`) remains valid.

pub mod Adapter;

pub mod Exchange;

pub use Adapter::*;

pub use Exchange::*;
