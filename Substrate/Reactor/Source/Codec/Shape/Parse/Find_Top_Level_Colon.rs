//! # Reactor::Codec::Shape::Parse::Find_Top_Level_Colon: one parser leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Parse::Find_Top_Level_Colon` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Reactor::Codec::Shape::Parse` router; parser behavior is unchanged.

/// Find the first `:` at top level.
pub(super) fn Fn(Text: &str) -> Option<usize> {
	Top_Level_Positions(Text)
		.into_iter()
		.find(|Index| Text[*Index..].starts_with(':'))
}


use super::Top_Level_Positions::Fn as Top_Level_Positions;
