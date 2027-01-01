//! # Identity::Configuration::Read::Declared: declared variables
//!
//! ## Contract
//!
//! - `Fn(<Inventory>, <Lookup>) -> Vec<(String, Option<String>)>`: every
//!   declared name, asked once, in inventory order.
//! - This is the only call site of the lookup: a name the inventory does not
//!   list is never asked for.
//!
//! ## Limits
//!
//! - Private to `Configuration::Read`.

/// Every declared name, asked once, in inventory order.
///
/// This is the only call site of the lookup: a name the inventory does not list
/// is never asked for, and a field read below can only answer from this list.
pub(super) fn Fn<Lookup: Fn(&str) -> Option<String>>(
	Inventory: &Inventory::IdentityInventory,

	Lookup: &Lookup,
) -> Vec<(String, Option<String>)> {
	Inventory
		.Environment
		.iter()
		.map(|Each| (Each.Name.clone(), Lookup(&Each.Name)))
		.collect()
}

use super::super::super::Inventory;
