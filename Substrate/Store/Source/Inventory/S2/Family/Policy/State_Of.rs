//! # LibraryStore::Inventory::S2::Family::Policy::State_Of

use super::*;

/// The state of one rail, or `None` when the rail has no policy row.
pub fn Fn<'a>(Row:&'a [Type], Rail:&str) -> Option<&'a str> {
	Spatial::Query::Filter::Lookup::Fn(Row, Rail)
}
