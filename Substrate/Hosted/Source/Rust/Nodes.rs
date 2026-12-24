//! # Hosted::Rust::Nodes: structured Rust emitter nodes
//!
//! Router for the node children; each child owns its contract.

#[path = "Indent.rs"]
pub mod Indent;

#[path = "Block.rs"]
pub mod Block;

#[path = "ConstTable.rs"]
pub mod ConstTable;

#[path = "Struct.rs"]
pub mod Struct;

#[path = "Field.rs"]
pub mod Field;

#[path = "Value.rs"]
pub mod Value;

#[path = "Quote.rs"]
pub mod Quote;
