//! # Reactor::Codec::Shape::Parse::Is_Conditional: one parser leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Parse::Is_Conditional` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Reactor::Codec::Shape::Parse` router; parser behavior is unchanged.

/// Whether `S` is a top-level conditional type `T extends U ? X : Y`.
pub(super) fn Fn(S: &str) -> bool {
	let mut Seen_Extends = false;

	for Index in Top_Level_Positions(S) {
		let Rest = &S[Index..];

		if !Seen_Extends {
			if let Some(After) = Rest.strip_prefix("extends") {
				let Before = S[..Index].chars().next_back();

				let Next = After.chars().next();

				if Before
					.map_or(true, |Character| !Is_Ident_Continue(Character))
					&& Next
						.map_or(true, |Character| !Is_Ident_Continue(Character))
				{
					Seen_Extends = true;
				}
			}
		} else if Rest.starts_with('?') {
			return true;
		}
	}

	false
}


use super::Top_Level_Positions::Fn as Top_Level_Positions;
use super::Is_Ident_Continue::Fn as Is_Ident_Continue;
