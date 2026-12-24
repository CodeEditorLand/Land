//! # LibraryStore::Inventory: the surface inventory: surfaces, providers, mechanisms, keybindings, menus, keys, tracked queries, S2 addresses and joins
//!
//! ## Limits
//!
//! - Declaration file only; each child owns its contract and its rows.
//!
//! ## Categories
//!
//! - `Surfaces` groups the surface inventory: `Key`, `Keybinding`, `Mechanism`,
//!   `Menu`, `Provider` and `Surface`.
//! - `Addresses` groups the S2 address families and their queries and joins:
//!   `Join`, `Query` (gated by the `Query` feature) and `S2`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`Inventory::<Child>`) remains valid.

pub mod Addresses;

pub mod Surfaces;

pub use Addresses::*;

pub use Surfaces::*;
