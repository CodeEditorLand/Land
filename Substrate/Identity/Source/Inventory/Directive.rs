//! # Identity::Inventory::Directive: the inventory, said the way Cargo reads it
//!
//! ## Contract
//!
//! - `Fn(&Inventory::IdentityInventory) -> Vec<String>`: return the `cargo:` directive
//!   lines for one inventory: `rerun-if-changed` for every file, directory and
//!   repository reference, and `rerun-if-env-changed` for every `External`
//!   environment name.
//! - `MUST` emit one line per inventory entry in inventory order and keep
//!   duplicates (mechanism: loop over the chained lists and `Out.Lines()`).
//! - `MUST` emit nothing for a `Cargo` class environment name and for an absent
//!   path (mechanism: empty `Cargo` match arm; `Absent` is never iterated).
//! - Refuses a glob, a deduplicated line and a watched absence (mechanism:
//!   `Watch_Exact` and `Watch_Env_Exact`; no dedup or absence loop).
//!
//! ## Limits
//!
//! - Does not watch `Absent` paths; Cargo treats a declared path that does not
//!   exist as stale on every build.
//! - Does not sort or deduplicate directive lines.
//! - Does not emit directives for Cargo-set variables.
//!
//! Because: a watched path and a hashed path are the same path stated once,
//! so editing one list cannot leave the other out of date.

/// The Cargo directives one inventory produces.
pub fn Fn(Inventory:&super::IdentityInventory) -> Vec<String> {

	let mut Out = Compositional::Build::Build::BuildBuild::New();

	for Each in Inventory
		.Files
		.iter()
		.chain(Inventory.Directories.iter())
		.chain(Inventory.References.iter())

	{
		Out.Watch_Exact(Each);
	}

	for Each in &Inventory.Environment {
		match Each.Class {
			Class::InventoryClass::External => {
				Out.Watch_Env_Exact(&Each.Name);
			},

			Class::InventoryClass::Cargo => {},
		}
	}

	Out.Lines()
}

use super::Class;
