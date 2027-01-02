//! # LibraryStore::Inventory::Provider::ID_Of: the canonical id of one provider surface

/// The canonical id of one provider surface.
pub fn Fn(Plane: &str, Channel: &str, Method: &str) -> String {
	match Method.is_empty() {
		true => format!("{Plane}/{Channel}"),

		false => format!("{Plane}/{Channel}/{Method}"),
	}
}

use super::*;
