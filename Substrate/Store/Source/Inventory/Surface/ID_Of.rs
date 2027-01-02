//! # LibraryStore::Inventory::Surface::ID_Of: the canonical id of one surface: `Plane/Mechanism/Key`, plus `/Method` when the mechanism is method-level

/// The canonical id of one surface: `Plane/Mechanism/Key`, plus `/Method` when
/// the mechanism is method-level.
pub fn Fn(Plane: &str, Mechanism: &str, Key: &str, Method: &str) -> String {
	match Method.is_empty() {
		true => format!("{Plane}/{Mechanism}/{Key}"),

		false => format!("{Plane}/{Mechanism}/{Key}/{Method}"),
	}
}

use super::*;
