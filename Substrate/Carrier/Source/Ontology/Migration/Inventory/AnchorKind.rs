//! # Carrier::Ontology::Migration::Inventory::AnchorKind: closed anchor family label
//!
//! ## Contract
//!
//! - `Enum` is the closed family label of one derived `AnchorRow`:
//!   `Declaration`, `Item` or `Test`; default `Test`.
//!
//! ## Limits
//!
//! - Label only; anchor derivation and resolution live in the Snapshot query
//!   owner.

crate::Define_Closed_Enum!(Enum, Default = Test, Test, Declaration, Item);
