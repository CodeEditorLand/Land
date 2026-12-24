//! # LibraryStore::Inventory::Provider::Id_Of

use super::*;

/// The canonical id of one provider surface.
pub fn Fn(Plane:&str, Channel:&str, Method:&str) -> String {
	match Method.is_empty() {
		true => format!("{Plane}/{Channel}"),

		false => format!("{Plane}/{Channel}/{Method}"),
	}
}
