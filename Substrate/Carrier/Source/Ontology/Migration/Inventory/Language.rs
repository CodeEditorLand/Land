//! # Carrier::Ontology::Migration::Inventory::Language: closed source language label
//!
//! ## Contract
//!
//! - `Enum` is the closed source language label of one inventory file or
//!   declaration: `Rust` or `TypeScript`; default `Rust`.
//!
//! ## Limits
//!
//! - Label only; parsing and origin inference stay with the Maintain
//!   derivation owner.

crate::Define_Closed_Enum!(Enum, Default = Rust, Rust, TypeScript);
