//! # Identity::Inventory::Variable: one declared environment name
//!
//! ## Contract
//!
//! - `Fn(<Name>, <Class>) -> Environment::InventoryEnvironment`: one declared
//!   environment name, with the class that says who sets it.
//!
//! ## Limits
//!
//! - Copies the name and class as given.

/// One declared environment name, with the class that says who sets it.
pub(super) fn Fn(
	Name: &str,

	Class: Class::InventoryClass,
) -> Environment::InventoryEnvironment {
	Environment::InventoryEnvironment { Class, Name: Name.to_string() }
}

use super::{Class, Environment};
