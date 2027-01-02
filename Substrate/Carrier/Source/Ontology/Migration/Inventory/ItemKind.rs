//! # Carrier::Ontology::Migration::Inventory::ItemKind: closed item declaration label
//!
//! ## Contract
//!
//! - `Enum` is the closed item-declaration label recorded by `ItemRow`:
//!   `Function`, `Const`, `Static`, `Variable`; default `Function`.
//!
//! ## Limits
//!
//! - Label only; item discovery lives with the Maintain inventory owner.

crate::Define_Closed_Enum!(Enum, Default = Function, Function, Const, Static, Variable);
