//! # Spatial::Query::Filter::Path_Cell: the deepest cell of a path
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> Option<u64>` MUST return the deepest cell of a `>`-joined
//!   path when every segment parses.
//!
//! ## Limits
//!
//! - None when any segment does not parse.

pub(super) fn Fn(Path:&str) -> Option<u64> {

	let mut Last = None;

	for Segment in crate::Cell::Region::Path_Cells::Fn(Path) {
		Last = Some(crate::Cell::Address::Parse_Key::Fn(&Segment).ok()?);
	}

	Last
}
