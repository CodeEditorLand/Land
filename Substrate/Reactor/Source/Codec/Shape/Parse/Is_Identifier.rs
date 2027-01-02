//! # Reactor::Codec::Shape::Parse::Is_Identifier: one parser leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Parse::Is_Identifier` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Reactor::Codec::Shape::Parse` router; parser behavior is unchanged.

/// Whether `Text` is one identifier.
pub fn Fn(Text: &str) -> bool {
	let mut Chars = Text.chars();

	let Some(First) = Chars.next() else {
		return false;
	};

	if !Is_Ident_Start(First) {
		return false;
	}

	Chars.all(Is_Ident_Continue)
}


use super::Is_Ident_Start::Fn as Is_Ident_Start;
use super::Is_Ident_Continue::Fn as Is_Ident_Continue;
