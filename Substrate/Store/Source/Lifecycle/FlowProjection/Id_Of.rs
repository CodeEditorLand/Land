//! # LibraryStore::Lifecycle::FlowProjection::Id_Of

use super::*;

/// The canonical id of one projection: `Template/Selection`.
pub fn Fn(Template:&str, Selection:&str) -> String {
	format!("{Template}/{Selection}")
}
