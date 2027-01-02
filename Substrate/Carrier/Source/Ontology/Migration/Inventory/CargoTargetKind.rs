//! # Carrier::Ontology::Migration::Inventory::CargoTargetKind: closed Cargo target label
//!
//! ## Contract
//!
//! - `Enum` is the closed Cargo target kind recorded by `CargoTargetRow`:
//!   `Lib`, `Bin`, `Test`, `Bench`, `Example`; default `Lib`.
//!
//! ## Limits
//!
//! - Label only; Cargo.toml target discovery lives with the Maintain inventory
//!   owner.

crate::Define_Closed_Enum!(Enum, Default = Lib, Lib, Bin, Test, Bench, Example);
