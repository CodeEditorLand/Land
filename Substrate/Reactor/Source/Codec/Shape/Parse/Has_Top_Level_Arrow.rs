//! # Reactor::Codec::Shape::Parse::Has_Top_Level_Arrow: one parser leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Parse::Has_Top_Level_Arrow` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Reactor::Codec::Shape::Parse` router; parser behavior is unchanged.

/// Whether `S` has a `=>` at top level.
pub(super) fn Fn(S: &str) -> bool {
	Top_Level_Positions(S).into_iter().any(|Index| S[Index..].starts_with("=>"))
}


use super::Top_Level_Positions::Fn as Top_Level_Positions;
