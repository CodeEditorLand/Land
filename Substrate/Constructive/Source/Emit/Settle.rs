//! # Constructive::Emit::Settle: expanded and settled registry emitters
//!
//! ## Contract
//!
//! - `Expanded_Table` declares the expanded-only tables and their
//!   `Expanded_Registries()` list.
//! - `Table` declares the settled tables and their `Registries()` list.
//! - `Settle_Expanded_Registries::Fn` writes every expanded-only registry.
//! - `Settle_Registries::Fn` folds, expands and settles the full registry set.

pub mod Expanded_Table;

pub mod Table;

pub mod Settle_Expanded_Registries;

pub mod Settle_Registries;
