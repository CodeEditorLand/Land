//! # Reactor::Codec::Shape::Parse::Is_Ident_Start: one parser leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Parse::Is_Ident_Start` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Reactor::Codec::Shape::Parse` router; parser behavior is unchanged.

/// Whether `Character` can start an identifier.
pub(super) fn Fn(Character: char) -> bool {
	Character.is_ascii_alphabetic() || Character == '_' || Character == '$'
}
