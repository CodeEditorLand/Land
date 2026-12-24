//! # LibraryStore::Contract::Model: the model declarations: capabilities, compositions, conditions, constraints, features and schemas
//!
//! Router for the model children; each child owns its contract.

#[path = "Capability.rs"]
pub mod Capability;

#[path = "Composition.rs"]
pub mod Composition;

#[path = "Condition.rs"]
pub mod Condition;

#[path = "Constraint.rs"]
pub mod Constraint;

#[path = "Feature.rs"]
pub mod Feature;

#[path = "Schema.rs"]
pub mod Schema;
