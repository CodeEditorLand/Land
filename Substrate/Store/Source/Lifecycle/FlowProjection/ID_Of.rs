//! # LibraryStore::Lifecycle::FlowProjection::ID_Of: the canonical id of one projection: `Template/Selection`

/// The canonical id of one projection: `Template/Selection`.
pub fn Fn(Template: &str, Selection: &str) -> String {
	format!("{Template}/{Selection}")
}

use super::*;
